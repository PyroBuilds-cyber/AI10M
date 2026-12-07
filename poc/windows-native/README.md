# AI10M Windows native port

This directory adds **native Windows x86_64** backends for the AI10M ideas. It
does not compile or execute the upstream AArch64/Linux guest binaries. The
original Linux PoCs are unchanged and remain the reference implementation.

The port targets Windows 10 and Windows 11 on x86_64. It was built and tested
on Windows 11 build `10.0.26300`; Windows 10 compatibility is by API level, not
by a separate Windows 10 machine (Windows 10 was not executed).

## What is ported, and how

| Upstream component | Windows implementation | Difference |
| --- | --- | --- |
| `lfi-runtime-minimal` (ARM64 Linux, 8-byte gate slots) | `lfi-fibers` | Each context is a Windows fiber with its own stack. It is a dense-context experiment, **not** an LFI sandbox and not binary-compatible with the ARM64 guest. |
| `scheduler-raw-threads` (ARM64 signal frame switch) | `scheduler-preemptive` | Uses `CreateThread` plus `SuspendThread`/`ResumeThread` for pre-emptive round-robin. No ARM64 register frame is preserved. |
| `ten-million-webservers` (smoltcp + TAP/TUN/AF_XDP/DPDK) | `webserver-winsock` | Kernel TCP through Winsock, with a worker pool. It preserves the HTTP response, not the user-space stack or kernel-bypass performance. |
| QEMU/HVF harness and ARM64 guests | not ported | Windows x64 cannot execute the ARM64 guest assembly natively; a Windows ARM64 host and a separate ARM64 build would be required. |

The Windows backends are deliberately separate from the Linux crates so the
upstream code, its tags and its build contract remain intact.

## Requirements

- Windows 10 or Windows 11, x86_64.
- Rust with the `x86_64-pc-windows-gnullvm` target. The installed Rust 1.99.1
  provides it, plus the bundled `rust-lld`.
- No Visual Studio requirement for the default build. The optional MSVC target
  needs the MSVC build tools and the `x86_64-pc-windows-msvc` Rust std. If that target is
  not installed globally, pass an extracted sysroot with `-MsvcSysroot`.
- No DPDK, AF_XDP, TAP driver or administrator privileges.

## Build and test

From this directory:

```powershell
.\build.ps1 -Test
.\build.ps1 -Release
```

The script uses `rust-lld.exe` from the Rust sysroot as the linker. It finds
the sysroot with `rustc --print sysroot`, so it does not hard-code a machine
path. `-Msvc` selects `x86_64-pc-windows-msvc`; run it from a Visual Studio
Developer PowerShell and install the MSVC Rust target first, or add
`-MsvcSysroot <extracted-rust-std-sysroot>`. The optional MSVC path was exercised
with an early four-test snapshot, not the current full suite; the default gnullvm
path above is the one re-verified for this contribution.

The crate includes `rust-toolchain.toml`, which selects
`stable-x86_64-pc-windows-gnullvm` with `clippy` and `rustfmt`. This is
required so `cargo clippy --all-targets --target x86_64-pc-windows-gnullvm -- -D warnings`
uses the GNU/LLVM Clippy driver and target standard library instead of the
MSVC default. Install the toolchain and components with `rustup` if they are
not present.

## Run

```powershell
.\target\x86_64-pc-windows-gnullvm\release\lfi-fibers.exe --fibers 10000 --rounds 4
.\target\x86_64-pc-windows-gnullvm\release\scheduler-preemptive.exe --threads 5 --duration-ms 250 --quantum-ms 2
.\target\x86_64-pc-windows-gnullvm\release\webserver-winsock.exe --bind 127.0.0.1:8080 --workers 4
```

`webserver-winsock` runs until Ctrl-C unless `--requests N` is supplied. `N` is a hard
admission cap: once N request slots have been reserved, later connections are closed
without a response. For a bounded verification run:

```powershell
Start-Process .\target\x86_64-pc-windows-gnullvm\release\webserver-winsock.exe `
  -ArgumentList '--bind','127.0.0.1:18080','--workers','2','--requests','1'
curl.exe -sS http://127.0.0.1:18080/
```

The expected body is `ok` for a GET. HEAD returns the same headers with no body; an
oversized request (>64 KiB) receives `400 Bad Request`. Fiber output reports committed and
reserved stack values separately, plus process working set and peak working set;
`--stack-bytes 0` reports `default_stack=true` instead of pretending the default stack is
zero bytes.

### Soak tests

The normal suite contains thirteen integration tests plus three unit tests for fiber panic
cleanup, the HTTP admission-slot unwind guard and the worker panic boundary. One additional extended soak test is ignored by default. Run
the bounded and extended tests explicitly (the linker setting is the same one used by
`build.ps1`):

```powershell
$target = "x86_64-pc-windows-gnullvm"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = "$(rustc --print sysroot)\lib\rustlib\x86_64-pc-windows-gnullvm\bin\rust-lld.exe"
cargo test --target $target --test windows_native bounded_soak_suite -- --nocapture --test-threads=1
cargo test --target $target --test windows_native extended_soak_suite -- --ignored --nocapture --test-threads=1
```

The bounded suite runs 10 scheduler lifecycles, 10 fiber batches, 10 HTTP server
start/stop cycles and 90 concurrent/request-failure connections. The extended suite runs
20 of each and 180 HTTP requests. Both compare process working set and handle count before
and after the workload; the extended run has no per-session threshold for elapsed time,
only the same 64 MiB working-set and 16-handle bounds as the bounded run.

## Honest limits

- Fibers share one address space. There is no isolation, no syscall gate and no
  memory protection between contexts.
- The scheduler suspends and resumes OS threads. It is not the upstream raw
  ARM64 context switch and its overhead is not comparable.
- The webserver uses the Windows kernel TCP stack. It is not smoltcp, AF_XDP or
  DPDK, does not bypass the kernel, and makes no 10-million-connection claim.
- Windows 10 was not executed separately; the build uses APIs present on
  Windows 10 1507 and later, and the runtime reports the actual NT build.
- No benchmark from the upstream project is reproduced by this port.
