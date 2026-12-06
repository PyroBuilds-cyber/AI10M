// [TAG: WINDOWS_PLATFORM]
//! Small Win32 platform layer shared by the Windows backends.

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

pub fn cpu_count() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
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
