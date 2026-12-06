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
const WAIT_TIMEOUT: u32 = 258;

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
    pub context_switches: u64,
    pub total_work: u64,
    pub min_work: u64,
    pub elapsed_ms: u128,
}

unsafe fn stop_and_close(states: &[Box<WorkerState>], handles: &[Handle]) {
    for state in states {
        state.stop.store(true, Ordering::Release);
    }
    for handle in handles {
        ResumeThread(*handle);
    }
    for handle in handles {
        WaitForSingleObject(*handle, 5_000);
        CloseHandle(*handle);
    }
}

fn cleanup(states: &[Box<WorkerState>], handles: &[Handle]) {
    unsafe {
        stop_and_close(states, handles);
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
    while !states.iter().all(|state| state.started.load(Ordering::Acquire)) {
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
    let mut context_switches = 0u64;
    while schedule_started.elapsed() < Duration::from_millis(duration_ms) {
        unsafe {
            ResumeThread(handles[current]);
        }
        std::thread::sleep(Duration::from_millis(quantum_ms));
        unsafe {
            SuspendThread(handles[current]);
        }
        current = (current + 1) % threads;
        context_switches += 1;
    }

    for state in &states {
        state.stop.store(true, Ordering::Release);
    }
    for handle in &handles {
        unsafe {
            ResumeThread(*handle);
        }
    }
    for handle in &handles {
        let wait = unsafe { WaitForSingleObject(*handle, 5_000) };
        unsafe {
            CloseHandle(*handle);
        }
        if wait == WAIT_TIMEOUT {
            return Err("a worker did not stop within five seconds".into());
        }
        if wait != WAIT_OBJECT_0 {
            return Err(format!("WaitForSingleObject returned {wait}"));
        }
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
        context_switches,
        total_work,
        min_work,
        elapsed_ms: started.elapsed().as_millis(),
    })
}
