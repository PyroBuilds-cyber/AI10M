// [TAG: WINDOWS_SCHEDULER]
//! Pre-emptive round-robin scheduling over native Windows worker threads.
//!
//! The upstream scheduler saves and replaces an ARM64 Linux signal frame.
//! Windows exposes a different primitive: suspend/resume a thread from a
//! scheduler thread. This PoC uses that primitive and keeps each worker's hot
//! loop allocation-free so suspension is safe at the granularity demonstrated
//! here. It is a scheduling experiment, not a general-purpose thread pool.

use crate::platform::TimerResolution;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

type Handle = *mut c_void;
const CREATE_SUSPENDED: u32 = 0x0000_0004;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_INFINITE: u32 = u32::MAX;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateThread(
        attributes: *mut c_void,
        stack_size: usize,
        start: unsafe extern "system" fn(*mut c_void) -> u32,
        parameter: *mut c_void,
        flags: u32,
        thread_id: *mut u32,
    ) -> Handle;
    fn ResumeThread(thread: Handle) -> u32;
    fn SuspendThread(thread: Handle) -> u32;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn CloseHandle(handle: Handle) -> i32;
}

struct WorkerState {
    work: AtomicU64,
    started: AtomicBool,
    stop: AtomicBool,
}

unsafe extern "system" fn worker_entry(parameter: *mut c_void) -> u32 {
    let state = &*(parameter as *const WorkerState);
    state.started.store(true, Ordering::Release);
    while !state.stop.load(Ordering::Acquire) {
        state.work.fetch_add(1, Ordering::Relaxed);
        std::hint::spin_loop();
    }
    0
}

#[derive(Debug, Clone)]
pub struct SchedulerReport {
    pub threads: usize,
    pub quantum_ms: u64,
    pub quanta: u64,
    pub total_work: u64,
    pub min_work: u64,
    pub elapsed_ms: u128,
}

/// Stop, resume, wait for and close every created worker. It always attempts
/// to close every handle, and returns the first failure after doing so.
unsafe fn shutdown(states: &[Box<WorkerState>], handles: &[Handle]) -> Result<(), String> {
    for state in states {
        state.stop.store(true, Ordering::Release);
    }

    let mut first_error: Option<String> = None;
    for handle in handles {
        if ResumeThread(*handle) == u32::MAX && first_error.is_none() {
            first_error = Some(format!(
                "ResumeThread failed during shutdown: {}",
                std::io::Error::last_os_error()
            ));
        }
    }

    for handle in handles {
        // Wait until the worker has actually returned before closing its
        // handle or dropping its state. The hot loop is allocation-free, so a
        // bounded stop signal is sufficient; a timeout would risk a use-after-
        // free if the thread were still running.
        let wait = WaitForSingleObject(*handle, WAIT_INFINITE);
        if wait != WAIT_OBJECT_0 && first_error.is_none() {
            first_error = Some(format!("WaitForSingleObject returned {wait}"));
        }
        let closed = CloseHandle(*handle);
        if closed == 0 && first_error.is_none() {
            first_error = Some(format!(
                "CloseHandle failed during shutdown: {}",
                std::io::Error::last_os_error()
            ));
        }
    }

    match first_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

fn cleanup(states: &[Box<WorkerState>], handles: &[Handle]) {
    unsafe {
        let _ = shutdown(states, handles);
    }
}

/// Run `threads` workers, rotating the runnable thread every `quantum_ms`.
pub fn run(threads: usize, duration_ms: u64, quantum_ms: u64) -> Result<SchedulerReport, String> {
    if threads == 0 {
        return Err("threads must be greater than zero".into());
    }
    if duration_ms == 0 {
        return Err("duration_ms must be greater than zero".into());
    }
    if quantum_ms == 0 || quantum_ms > 1_000 {
        return Err("quantum_ms must be between 1 and 1000".into());
    }

    let _timer = TimerResolution::new(1);
    let started = Instant::now();
    let mut states: Vec<Box<WorkerState>> = Vec::with_capacity(threads);
    let mut handles: Vec<Handle> = Vec::with_capacity(threads);

    for id in 0..threads {
        let state = Box::new(WorkerState {
            work: AtomicU64::new(0),
            started: AtomicBool::new(false),
            stop: AtomicBool::new(false),
        });
        let parameter = (&*state as *const WorkerState).cast_mut().cast::<c_void>();
        let mut thread_id = 0u32;
        let handle = unsafe {
            CreateThread(
                std::ptr::null_mut(),
                0,
                worker_entry,
                parameter,
                CREATE_SUSPENDED,
                &mut thread_id,
            )
        };
        if handle.is_null() {
            let error = std::io::Error::last_os_error();
            cleanup(&states, &handles);
            return Err(format!("CreateThread failed for worker {id}: {error}"));
        }
        states.push(state);
        handles.push(handle);
    }

    for handle in &handles {
        if unsafe { ResumeThread(*handle) } == u32::MAX {
            let error = std::io::Error::last_os_error();
            cleanup(&states, &handles);
            return Err(format!("ResumeThread failed: {error}"));
        }
    }

    let startup_deadline = Instant::now() + Duration::from_secs(2);
    while !states
        .iter()
        .all(|state| state.started.load(Ordering::Acquire))
    {
        if Instant::now() >= startup_deadline {
            cleanup(&states, &handles);
            return Err("workers did not start within two seconds".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    // All workers are running; park them all before starting the round-robin.
    for handle in &handles {
        if unsafe { SuspendThread(*handle) } == u32::MAX {
            let error = std::io::Error::last_os_error();
            cleanup(&states, &handles);
            return Err(format!("SuspendThread failed: {error}"));
        }
    }

    let schedule_started = Instant::now();
    let mut current = 0usize;
    let mut quanta = 0u64;
    while schedule_started.elapsed() < Duration::from_millis(duration_ms) {
        if unsafe { ResumeThread(handles[current]) } == u32::MAX {
            cleanup(&states, &handles);
            return Err(format!(
                "ResumeThread failed for worker {current}: {}",
                std::io::Error::last_os_error()
            ));
        }
        std::thread::sleep(Duration::from_millis(quantum_ms));
        if unsafe { SuspendThread(handles[current]) } == u32::MAX {
            cleanup(&states, &handles);
            return Err(format!(
                "SuspendThread failed for worker {current}: {}",
                std::io::Error::last_os_error()
            ));
        }
        current = (current + 1) % threads;
        quanta += 1;
    }

    unsafe {
        shutdown(&states, &handles)?;
    }

    let mut total_work = 0u64;
    let mut min_work = u64::MAX;
    for state in &states {
        let work = state.work.load(Ordering::Relaxed);
        total_work = total_work.saturating_add(work);
        min_work = min_work.min(work);
    }

    Ok(SchedulerReport {
        threads,
        quantum_ms,
        quanta,
        total_work,
        min_work,
        elapsed_ms: started.elapsed().as_millis(),
    })
}
