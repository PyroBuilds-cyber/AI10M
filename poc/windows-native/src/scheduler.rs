// [TAG: WINDOWS_SCHEDULER]
// Provenance: branch-introduced Windows scheduler, informed by the Agentic Brain
// decision "Windows native port architecture" (mem-6bd854899703933e).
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
use std::sync::Arc;
use std::time::{Duration, Instant};

type Handle = *mut c_void;
const CREATE_SUSPENDED: u32 = 0x0000_0004;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const STOP_TIMEOUT_MS: u32 = 5_000;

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
    // The raw pointer is a strong Arc reference created before CreateThread.
    // Holding it keeps WorkerState alive even if shutdown has to give up on a
    // suspended thread and close its handle.
    let state = unsafe { Arc::from_raw(parameter as *const WorkerState) };
    let mut announced = false;
    while !state.stop.load(Ordering::Acquire) {
        state.work.fetch_add(1, Ordering::Relaxed);
        if !announced {
            // Announce readiness only after the first unit of work. The
            // scheduler parks all workers after `started` is observed, so this
            // guarantees every worker has a nonzero work count before the
            // first scheduling quantum.
            state.started.store(true, Ordering::Release);
            announced = true;
        }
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
/// to close every handle, and returns the first failure after doing so. A
/// worker that fails to resume is bounded by STOP_TIMEOUT_MS; its Arc keeps
/// the state alive even if the thread remains suspended.
unsafe fn shutdown(states: &[Arc<WorkerState>], handles: &[Handle]) -> Result<(), String> {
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

    // Use one deadline for the whole worker set. Waiting for each handle with
    // a full five-second timeout could otherwise make shutdown take five
    // seconds per worker and defeat the bounded-shutdown guarantee.
    let deadline = Instant::now() + Duration::from_millis(STOP_TIMEOUT_MS as u64);
    for handle in handles {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let wait_ms = remaining.as_millis().min(u32::MAX as u128) as u32;
        let wait = WaitForSingleObject(*handle, wait_ms);
        if wait == WAIT_TIMEOUT && first_error.is_none() {
            first_error = Some("a worker did not stop within five seconds total".into());
        } else if wait != WAIT_OBJECT_0 && wait != WAIT_TIMEOUT && first_error.is_none() {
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

fn with_cleanup(primary: String, states: &[Arc<WorkerState>], handles: &[Handle]) -> String {
    match unsafe { shutdown(states, handles) } {
        Ok(()) => primary,
        Err(cleanup) => format!("{primary}; cleanup failed: {cleanup}"),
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
    let mut states: Vec<Arc<WorkerState>> = Vec::with_capacity(threads);
    let mut handles: Vec<Handle> = Vec::with_capacity(threads);

    for id in 0..threads {
        let state = Arc::new(WorkerState {
            work: AtomicU64::new(0),
            started: AtomicBool::new(false),
            stop: AtomicBool::new(false),
        });
        let worker_ref = Arc::into_raw(Arc::clone(&state));
        let parameter = worker_ref as *mut c_void;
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
            unsafe {
                drop(Arc::from_raw(worker_ref));
            }
            let primary = format!("CreateThread failed for worker {id}: {error}");
            return Err(with_cleanup(primary, &states, &handles));
        }
        states.push(state);
        handles.push(handle);
    }

    for handle in &handles {
        if unsafe { ResumeThread(*handle) } == u32::MAX {
            let error = std::io::Error::last_os_error();
            let primary = format!("ResumeThread failed: {error}");
            return Err(with_cleanup(primary, &states, &handles));
        }
    }

    let startup_deadline = Instant::now() + Duration::from_secs(2);
    while !states
        .iter()
        .all(|state| state.started.load(Ordering::Acquire))
    {
        if Instant::now() >= startup_deadline {
            let primary = "workers did not start within two seconds".to_string();
            return Err(with_cleanup(primary, &states, &handles));
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    // All workers are running; park them all before starting the round-robin.
    for handle in &handles {
        if unsafe { SuspendThread(*handle) } == u32::MAX {
            let error = std::io::Error::last_os_error();
            let primary = format!("SuspendThread failed: {error}");
            return Err(with_cleanup(primary, &states, &handles));
        }
    }

    let schedule_started = Instant::now();
    let mut current = 0usize;
    let mut quanta = 0u64;
    while schedule_started.elapsed() < Duration::from_millis(duration_ms) {
        if unsafe { ResumeThread(handles[current]) } == u32::MAX {
            let primary = format!(
                "ResumeThread failed for worker {current}: {}",
                std::io::Error::last_os_error()
            );
            return Err(with_cleanup(primary, &states, &handles));
        }
        std::thread::sleep(Duration::from_millis(quantum_ms));
        if unsafe { SuspendThread(handles[current]) } == u32::MAX {
            let primary = format!(
                "SuspendThread failed for worker {current}: {}",
                std::io::Error::last_os_error()
            );
            return Err(with_cleanup(primary, &states, &handles));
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
