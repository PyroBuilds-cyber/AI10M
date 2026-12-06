// [TAG: WINDOWS_PLATFORM]
// Provenance: branch-introduced evidence layer, informed by the Agentic Brain
// decision "Windows native port architecture" (mem-6bd854899703933e).
//! Small Win32 platform layer shared by the Windows backends.

use std::ffi::c_void;
use std::fmt;

const WINDOWS_10_BUILD: u32 = 10_240;
const WINDOWS_11_BUILD: u32 = 22_000;

#[repr(C)]
struct OsVersionInfoW {
    os_version_info_size: u32,
    major_version: u32,
    minor_version: u32,
    build_number: u32,
    platform_id: u32,
    csd_version: [u16; 128],
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlGetVersion(info: *mut OsVersionInfoW) -> i32;
}

#[repr(C)]
struct ProcessMemoryCounters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn GetProcessHandleCount(process: *mut c_void, count: *mut u32) -> i32;
    fn K32GetProcessMemoryInfo(
        process: *mut c_void,
        counters: *mut ProcessMemoryCounters,
        cb: u32,
    ) -> i32;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemorySnapshot {
    pub working_set_bytes: usize,
    pub peak_working_set_bytes: usize,
}

/// Read the number of open kernel handles in the process. Used by soak tests
/// to detect a fiber/thread/socket handle leak that working-set `RSS` misses.
pub fn handle_count() -> Option<u32> {
    let mut count = 0u32;
    let ok = unsafe { GetProcessHandleCount(GetCurrentProcess(), &mut count) };
    (ok != 0).then_some(count)
}

/// Read the process working set and peak working set. Returns `None` if the
/// API is unavailable; callers must not treat stack counters as RSS.
pub fn memory_snapshot() -> Option<MemorySnapshot> {
    let mut counters: ProcessMemoryCounters = unsafe { std::mem::zeroed() };
    counters.cb = std::mem::size_of::<ProcessMemoryCounters>() as u32;
    let ok = unsafe {
        K32GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut counters,
            std::mem::size_of::<ProcessMemoryCounters>() as u32,
        )
    };
    (ok != 0).then_some(MemorySnapshot {
        working_set_bytes: counters.working_set_size,
        peak_working_set_bytes: counters.peak_working_set_size,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowsVersion {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
}

impl WindowsVersion {
    pub fn name(self) -> &'static str {
        if self.build >= WINDOWS_11_BUILD {
            "Windows 11"
        } else if self.build >= WINDOWS_10_BUILD {
            "Windows 10"
        } else {
            "unsupported Windows"
        }
    }

    pub fn is_supported(self) -> bool {
        self.build >= WINDOWS_10_BUILD
    }
}

impl fmt::Display for WindowsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}.{}.{}",
            self.name(),
            self.major,
            self.minor,
            self.build
        )
    }
}

/// Read the real NT version. `GetVersionEx` is compatibility-shimmed unless a
/// manifest opts in, so the port uses `RtlGetVersion` from ntdll.
pub fn version() -> Result<WindowsVersion, String> {
    let mut info = OsVersionInfoW {
        os_version_info_size: std::mem::size_of::<OsVersionInfoW>() as u32,
        major_version: 0,
        minor_version: 0,
        build_number: 0,
        platform_id: 0,
        csd_version: [0; 128],
    };
    let status = unsafe { RtlGetVersion(&mut info) };
    if status != 0 {
        return Err(format!("RtlGetVersion failed with NTSTATUS 0x{status:08x}"));
    }
    Ok(WindowsVersion {
        major: info.major_version,
        minor: info.minor_version,
        build: info.build_number,
    })
}

// The self-contained gnullvm sysroot does not ship winmm.lib. A raw-dylib
// import still binds to the system winmm.dll without a separate SDK import
// library.
#[link(name = "winmm", kind = "raw-dylib")]
unsafe extern "system" {
    fn timeBeginPeriod(period: u32) -> u32;
    fn timeEndPeriod(period: u32) -> u32;
}

/// Raise the scheduler timer resolution while a latency-sensitive experiment
/// is running. Windows restores the previous resolution on drop.
pub struct TimerResolution {
    period_ms: u32,
}

impl TimerResolution {
    pub fn new(period_ms: u32) -> Self {
        let period_ms = period_ms.max(1);
        unsafe {
            timeBeginPeriod(period_ms);
        }
        Self { period_ms }
    }
}

impl Drop for TimerResolution {
    fn drop(&mut self) {
        unsafe {
            timeEndPeriod(self.period_ms);
        }
    }
}
