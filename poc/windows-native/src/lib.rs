// [TAG: WINDOWS_PORT]
// Provenance: branch-introduced module boundaries, informed by the Agentic Brain
// decision "Windows native port architecture" (mem-6bd854899703933e).
//! Native Windows x86_64 backends for the AI10M experiments.
//!
//! The upstream PoCs are AArch64/Linux-specific. This crate does not try to
//! execute ARM64 guest code on Windows. It provides native Windows equivalents
//! for the three mechanisms that can be expressed with Win32:
//!
//! * `fibers` — many low-overhead execution contexts in one OS thread;
//! * `scheduler` — pre-emptive round-robin over Windows worker threads;
//! * `webserver` — a native Winsock HTTP backend.
//!
//! The Linux/AArch64 sources remain the reference implementation. See
//! `poc/windows-native/README.md` for the semantic differences.

#![cfg_attr(not(all(windows, target_arch = "x86_64")), allow(dead_code))]

#[cfg(not(all(windows, target_arch = "x86_64")))]
compile_error!("ai10m-windows targets Windows 10/11 x86_64 only");

pub mod fibers;
pub mod platform;
pub mod scheduler;
pub mod webserver;
