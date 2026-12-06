// [TAG: WINDOWS_FIBER_RUNTIME]
// Provenance: branch-introduced Windows fiber backend, informed by the Agentic
// Brain decision "Windows native port architecture" (mem-6bd854899703933e).
//! Dense execution contexts using Windows fibers.
//!
//! This is the Windows analogue of the LFI PoC's "many guests, one host
//! thread" shape. It deliberately does **not** claim LFI isolation: every
//! fiber shares the process address space. Unlike the ARM64 LFI slot array,
//! each fiber owns a stack.

use crate::platform::memory_snapshot;
use std::cell::Cell;
use std::ffi::c_void;
use std::time::Instant;

type FiberHandle = *mut c_void;

#[cfg(test)]
static TEST_PANIC_AFTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn ConvertThreadToFiber(parameter: *mut c_void) -> FiberHandle;
    fn ConvertFiberToThread() -> i32;
    fn CreateFiberEx(
        stack_commit: usize,
        stack_reserve: usize,
        flags: u32,
        start: unsafe extern "system" fn(*mut c_void),
        parameter: *mut c_void,
    ) -> FiberHandle;
    fn SwitchToFiber(fiber: FiberHandle);
    fn DeleteFiber(fiber: FiberHandle);
}

// Fibers alternate on one OS thread. `Cell` gives both the fiber entry point
// and the scheduler shared references to this state without creating two
// overlapping `&mut` borrows across a stack switch. There is no concurrent
// access: only one fiber or the scheduler runs at a time.
struct FiberState {
    rounds: u64,
    work: Cell<u64>,
    done: Cell<bool>,
    failed: Cell<bool>,
    scheduler: FiberHandle,
    handle: FiberHandle,
}

#[derive(Debug, Clone)]
pub struct FiberReport {
    pub fibers: usize,
    pub rounds: u64,
    pub switches: u64,
    pub total_work: u64,
    pub committed_stack_bytes: usize,
    pub reserved_stack_bytes: usize,
    pub default_stack: bool,
    pub working_set_bytes: Option<usize>,
    pub peak_working_set_bytes: Option<usize>,
    pub elapsed_ms: u128,
}

unsafe extern "system" fn fiber_entry(parameter: *mut c_void) {
    // A shared reference is sound because `work` and `done` use `Cell` and
    // only one fiber runs at a time. Never hold a `&mut FiberState` across
    // `SwitchToFiber`: the scheduler also accesses the same fields there.
    let state = unsafe { &*(parameter as *const FiberState) };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for _ in 0..state.rounds {
            #[cfg(test)]
            if TEST_PANIC_AFTER.load(std::sync::atomic::Ordering::Relaxed) == state.work.get() {
                panic!("simulated fiber panic");
            }
            state.work.set(state.work.get().wrapping_add(1));
            SwitchToFiber(state.scheduler);
        }
    }));
    if result.is_err() {
        // A panic must not unwind through a fiber boundary. Record it, mark
        // the fiber done, and switch back so the scheduler can clean up all
        // fibers and return a normal error.
        state.failed.set(true);
    }
    state.done.set(true);
    // The scheduler observes `done` and never resumes this fiber again.
    SwitchToFiber(state.scheduler);
    std::process::abort();
}

/// Create `fibers` independent contexts, round-robin them for `rounds` each,
/// and return the observed work counts.
///
/// `stack_bytes` is passed as both the initial commit and the reserve size to
/// `CreateFiberEx`; the report keeps those values separate. A value of 0 asks
/// Windows for its default stack, whose sizes are not measured here
/// (`default_stack` is then true and the byte counters are zero).
pub fn run(fibers: usize, rounds: u64, stack_bytes: usize) -> Result<FiberReport, String> {
    if fibers == 0 {
        return Err("fibers must be greater than zero".into());
    }
    if stack_bytes != 0 && stack_bytes < 16 * 1024 {
        return Err("stack_bytes must be zero or at least 16 KiB".into());
    }

    let committed_stack_bytes = fibers
        .checked_mul(if stack_bytes == 0 { 0 } else { stack_bytes })
        .ok_or_else(|| "fiber committed stack accounting overflow".to_string())?;
    let reserved_stack_bytes = fibers
        .checked_mul(stack_bytes)
        .ok_or_else(|| "fiber reserved stack accounting overflow".to_string())?;

    let started = Instant::now();
    let scheduler = unsafe { ConvertThreadToFiber(std::ptr::null_mut()) };
    if scheduler.is_null() {
        return Err(format!(
            "ConvertThreadToFiber failed: {}",
            std::io::Error::last_os_error()
        ));
    }

    let mut states: Vec<Box<FiberState>> = Vec::with_capacity(fibers);
    let mut handles: Vec<FiberHandle> = Vec::with_capacity(fibers);

    for id in 0..fibers {
        let mut state = Box::new(FiberState {
            rounds,
            work: Cell::new(0),
            done: Cell::new(false),
            failed: Cell::new(false),
            scheduler,
            handle: std::ptr::null_mut(),
        });
        let parameter = state.as_mut() as *mut FiberState as *mut c_void;
        let handle = unsafe { CreateFiberEx(stack_bytes, stack_bytes, 0, fiber_entry, parameter) };
        if handle.is_null() {
            let error = std::io::Error::last_os_error();
            for handle in &handles {
                unsafe {
                    DeleteFiber(*handle);
                }
            }
            unsafe {
                ConvertFiberToThread();
            }
            return Err(format!("CreateFiberEx failed for fiber {id}: {error}"));
        }
        state.handle = handle;
        states.push(state);
        handles.push(handle);
    }

    let mut switches = 0u64;
    let mut remaining = fibers;
    while remaining > 0 {
        for state in states.iter() {
            if state.done.get() {
                continue;
            }
            unsafe {
                SwitchToFiber(state.handle);
            }
            switches += 1;
            if state.done.get() {
                remaining -= 1;
            }
        }
    }

    let total_work = states.iter().map(|state| state.work.get()).sum();
    let failed = states.iter().any(|state| state.failed.get());
    for handle in &handles {
        unsafe {
            DeleteFiber(*handle);
        }
    }
    if unsafe { ConvertFiberToThread() } == 0 {
        return Err(format!(
            "ConvertFiberToThread failed: {}",
            std::io::Error::last_os_error()
        ));
    }

    if failed {
        return Err("a fiber panicked".to_string());
    }

    let memory = memory_snapshot();
    Ok(FiberReport {
        fibers,
        rounds,
        switches,
        total_work,
        committed_stack_bytes,
        reserved_stack_bytes,
        default_stack: stack_bytes == 0,
        working_set_bytes: memory.map(|snapshot| snapshot.working_set_bytes),
        peak_working_set_bytes: memory.map(|snapshot| snapshot.peak_working_set_bytes),
        elapsed_ms: started.elapsed().as_millis(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fiber_panic_is_reported_after_cleanup() {
        TEST_PANIC_AFTER.store(1, std::sync::atomic::Ordering::Relaxed);
        let error = run(2, 2, 64 * 1024).expect_err("fiber panic");
        TEST_PANIC_AFTER.store(u64::MAX, std::sync::atomic::Ordering::Relaxed);
        assert!(error.contains("a fiber panicked"), "error: {error}");
    }
}
