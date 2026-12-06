# AI10M Provenance Map

This is the human-readable, repository-level provenance map for the
`PyroBuilds-cyber/AI10M` fork, branch
`webscale-intelligence/windows-support`.

It complements, and does not replace, the Agentic Brain. The Brain remains the
persistent, searchable provenance store; this file is the reviewable index for
the repository. Memory IDs are linked, not invented. Where no appropriate
record exists, the gap is named below.

| Field | Value |
|---|---|
| Fork | `PyroBuilds-cyber/AI10M` |
| Branch | `webscale-intelligence/windows-support` |
| Upstream | `artemyarulin/AI10M` |
| Upstream baseline | `ee88d8a2a77b9b43ecd7b16c42a2fdfd3d3ee714` |
| Branch HEAD before this commit | `49cfde1f57500be1bc68deab3a41d9458fe1efb4` |
| Map state | Committed on this branch (recover hash via §8) |
| Map version | 4 |
| Last verified | 2026-12-06 |
| Map scope | Fork contributions relative to upstream; current branch and relevant history |
| Root README | Byte-for-byte identical to upstream; not modified by this map |

The map was verified from the actual Git object database, the remote branch,
GitHub metadata, `CREDITS.md`, and the Agentic Brain records listed below. The
branch diff before this commit is **16 added files and no modified upstream
files**. This commit touches four branch-owned files in total — it adds
`PROVENANCE.md` as the 17th added file and updates three existing documents —
and it modifies no upstream file or pre-existing history.

### Authority and relationship to CREDITS

For provenance decisions, **this map is the repository-level authoritative
index**. `CREDITS.md` remains a separate attribution statement and source; it is
not silently rewritten by this map. Where `CREDITS.md` is incomplete or
ambiguous, the discrepancy is recorded in §6 rather than hidden. `CREDITS.md`
links to this map and uses the same role boundaries; both documents were
updated together in this commit, and future changes should keep the
cross-reference current.

The root `README.md` remains upstream documentation and must not be used as a
fork credit ledger.

## 1. Upstream Baseline

### Original project

- Repository: `artemyarulin/AI10M`
- Owner/maintainer: **Artem Yarulin** (`artemyarulin`, `artem.yarulin@kapteko.com`)
- Upstream `main`: `ee88d8a2a77b9b43ecd7b16c42a2fdfd3d3ee714`
- The six upstream commits are authored by Artem Yarulin.
- The fork correctly declares `artemyarulin/AI10M` as its parent.
- Fork `main` is exactly upstream `ee88d8a`; it has no fork commits or
  `CREDITS.md`.

The upstream README contains the original project description and links to the
author's `kapteko.com` articles. It does not contain an explicit author,
copyright, or licence statement.

### Files inherited unchanged

The upstream baseline contains **39 files**. None is modified by this branch:

```text
.gitignore
README.md
do.sh
guests/Makefile
guests/README.md
guests/busy_loop.s
guests/exit.s
guests/hello.s
guests/number_cruncher.s
guests/number_cruncher_duration.c
guests/reporter.s
guests/smallest_waiter.s
poc/lfi-runtime-minimal/Cargo.lock
poc/lfi-runtime-minimal/Cargo.toml
poc/lfi-runtime-minimal/Makefile
poc/lfi-runtime-minimal/link.ld
poc/lfi-runtime-minimal/main.rs
poc/lfi-runtime-minimal/rust-toolchain.toml
poc/scheduler-raw-threads/Cargo.toml
poc/scheduler-raw-threads/README.md
poc/scheduler-raw-threads/src/main.rs
poc/ten-million-webservers/Cargo.toml
poc/ten-million-webservers/README.md
poc/ten-million-webservers/build.rs
poc/ten-million-webservers/init_vms.sh
poc/ten-million-webservers/kernel.config
poc/ten-million-webservers/run_client_vm.sh
poc/ten-million-webservers/run_server_vm.sh
poc/ten-million-webservers/src/main.rs
poc/ten-million-webservers/src/network.rs
poc/ten-million-webservers/src/network_af_xdp.rs
poc/ten-million-webservers/src/network_dpdk_custom.c
poc/ten-million-webservers/src/network_dpdk_custom.rs
poc/ten-million-webservers/src/network_dpdk_net.rs
poc/ten-million-webservers/src/network_tap.rs
poc/ten-million-webservers/src/network_tun.rs
poc/ten-million-webservers/src/scheduler.rs
poc/ten-million-webservers/webserver_libc.c
poc/ten-million-webservers/webserver_raw_syscalls.c
```

The upstream components are the ARM64/Linux LFI runtime, raw-thread scheduler,
guests, QEMU harness, and ten-million-webservers PoCs. They remain the reference
implementation and are not ported in place.

### Preservation evidence

- `README.md` local and `origin/main` blob: `128b212986001f7461d6103df0371a79f9142ebb`
- `README.md` SHA-256: `518b82c734df7d0213ee08fc292155e76efc54e83bf35b2b5080cbc48e9596e3`
- `guests/README.md`: `6927ff2a37a3e03b06ef35eee54f46a770c542e7`
- `poc/scheduler-raw-threads/README.md`: `25effca7e29bd6360feed7055df886fd9519babc`
- `poc/ten-million-webservers/README.md`: `aa57fc053695d9d9edf1d4b82ec54dc543b77bd5`
- `git diff --name-status origin/main..HEAD` reports only additions, never
  modifications or deletions of upstream files.
- Fork `main` and upstream `main` are the same commit.

**Original authorship:** preserved structurally in Git history, the GitHub
parent relationship, and the untouched upstream files. `CREDITS.md` now names
Artem Yarulin and the parent repository; that naming rests on Git author
metadata and the GitHub parent link, not on a separate licence statement. See
[Outstanding Verification](#6-outstanding-verification).

**Original licensing:** no `LICENSE`, `LICENCE`, `COPYING`, `COPYRIGHT`,
`NOTICE`, `AUTHORS`, or `CONTRIBUTORS` file exists in upstream or at HEAD;
GitHub reports `license: null` for both repositories. There is no original
licence or copyright notice to preserve. The new Windows crate says
`license = "NOASSERTION"` in `poc/windows-native/Cargo.toml`. This is a
pre-existing upstream gap, not a fork deletion.

### No Pyrolift creation claim

The tracked fork tree at HEAD contains no literal `Pyrolift` string; this map
uses the term only in this negative check. The fork owner account
`PyroBuilds-cyber` has the GitHub display name `PyroLif Studio` and company
`PyroLif Expo`, but that is profile metadata, not a statement about original
authorship. The fork parent is `artemyarulin/AI10M`, the root README is
unchanged, and §4 separates Artem Yarulin's upstream authorship from the fork
roles. The fork does not imply that PyroLif/Pyrolift Studio created AI10M.

### Brain records for the baseline

- `mem-44425054eb415438` — AI10M acquired at `ee88d8a`; six commits, main only,
  no tags/submodules/licence; backup fsck clean.

## 2. Fork Contributions

### Inventory summary

| Metric | Value |
|---|---:|
| Upstream files inherited unchanged | 39 |
| Files added by the branch | 17 |
| Upstream files modified by the branch | 0 |
| Current HEAD tree files | 56 |
| Branch commits relative to upstream | 15 |

The 15 branch commits include 14 implementation/documentation commits by
Buffy/Codebuff and one historical research/tagging commit by WebScale
Intelligence. No upstream commit was rewritten. The full commit inventory is in
[Commit inventory](#commit-inventory).

### Added files

All paths below are additions relative to `origin/main`. “Added” is the commit
that introduced the path; “Later commits” lists material changes and the
tag-only commit `3e64fe7` where applicable.

| Added file | Added | Later commits | Contribution | Brain link |
|---|---|---|---|---|
| `CREDITS.md` | `92d9601` | this commit | Fork-specific attribution and acknowledgement document kept separate from the root README; records MuroAXO as an independent agentic-tooling organisation, names the upstream author, and records the commit execution identities. | `mem-b7c20f92dd3f43dc`; gap `mem-c8316737c88cfb4d`; decision `mem-d7fe31544dfb854e` |
| `PROVENANCE.md` | this commit | — | Human-readable repository-level provenance map (this document); links commits, tags, roles and records without changing the upstream README. | `mem-b7c20f92dd3f43dc`; `mem-5464f2248226bea8` |
| `poc/windows-native/.gitignore` | `350e99f` | — | Keeps the Windows build output out of Git. | `mem-5464f2248226bea8` (inventory) |
| `poc/windows-native/Cargo.lock` | `350e99f` | — | Dependency-free lockfile for the new crate. | `mem-9ed6a083cedd045f`; inventory `mem-5464f2248226bea8` |
| `poc/windows-native/Cargo.toml` | `350e99f` | `4254d42`, `3e64fe7` | Package, library, binaries, release profile, unwind requirement. | `mem-9ed6a083cedd045f`; architecture `mem-6bd854899703933e` |
| `poc/windows-native/README.md` | `350e99f` | `35ee1b6`, `8a6a5ae`, `39ceb26`, `a89a575`, `4254d42`, `3e64fe7`, `49cfde1`, this commit | Windows port scope, build/test/run instructions, soak tests, honest limits; the MSVC sysroot example is now a placeholder rather than a drive-letter path. | `mem-6bd854899703933e`; toolchain `mem-9ed6a083cedd045f`; MSVC `mem-4d2f885324180c1c`; Windows 10 limit `mem-5c46298c08715339`; docs `mem-371642c99d63fd1f` |
| `poc/windows-native/build.ps1` | `350e99f` | `3e64fe7`, this commit | Build/test entry point with gnullvm/rust-lld default and optional MSVC. | `mem-9ed6a083cedd045f`; MSVC `mem-4d2f885324180c1c`; tag `WINDOWS_BUILD` |
| `poc/windows-native/rust-toolchain.toml` | `49cfde1` | — | Pins `stable-x86_64-pc-windows-gnullvm` with `clippy` and `rustfmt` for driver/std consistency. | `mem-9ed6a083cedd045f`; map `mem-b7c20f92dd3f43dc` |
| `poc/windows-native/src/bin/lfi_fibers.rs` | `350e99f` | `35ee1b6`, `3e64fe7` | `lfi-fibers` CLI (`--fibers`, `--rounds`, `--stack-bytes`). | `mem-6bd854899703933e`; inventory `mem-5464f2248226bea8` |
| `poc/windows-native/src/bin/scheduler_preemptive.rs` | `350e99f` | `35ee1b6`, `3e64fe7` | `scheduler-preemptive` CLI (`--threads`, `--duration-ms`, `--quantum-ms`). | `mem-6bd854899703933e`; inventory `mem-5464f2248226bea8` |
| `poc/windows-native/src/bin/webserver_winsock.rs` | `350e99f` | `35ee1b6`, `8a6a5ae`, `3e64fe7` | `webserver-winsock` CLI (`--bind`, `--workers`, `--requests`) and run/stop loop. | `mem-6bd854899703933e`; inventory `mem-5464f2248226bea8` |
| `poc/windows-native/src/fibers.rs` | `350e99f` | `35ee1b6`, `a89a575`, `4254d42`, `c95df41`, `3e64fe7` | Windows fiber runtime, reporting, panic cleanup, test-only panic injection. | `mem-6bd854899703933e`; tag `WINDOWS_FIBER_RUNTIME` |
| `poc/windows-native/src/lib.rs` | `350e99f` | `35ee1b6`, `a89a575`, `3e64fe7` | Crate module boundaries and target guard. | `mem-6bd854899703933e`; tag `WINDOWS_PORT` |
| `poc/windows-native/src/platform.rs` | `350e99f` | `35ee1b6`, `a89a575`, `3e64fe7` | Win32 version, memory, handle and timer helpers. | `mem-6bd854899703933e`; tag `WINDOWS_PLATFORM` |
| `poc/windows-native/src/scheduler.rs` | `350e99f` | `35ee1b6`, `8a6a5ae`, `39ceb26`, `a89a575`, `3e64fe7` | Pre-emptive Windows thread scheduler and bounded shutdown. | `mem-6bd854899703933e`; tag `WINDOWS_SCHEDULER` |
| `poc/windows-native/src/webserver.rs` | `350e99f` | `35ee1b6`, `8a6a5ae`, `a89a575`, `4254d42`, `3e64fe7` | Winsock HTTP server, admission cap, panic boundary, request deadlines. | `mem-6bd854899703933e`; tag `WINDOWS_WEBSERVER` |
| `poc/windows-native/tests/windows_native.rs` | `350e99f` | `35ee1b6`, `8a6a5ae`, `39ceb26`, `a89a575`, `4254d42`, `3e64fe7` | 3 unit tests plus 13 active integration tests and 1 ignored extended soak; bounded soak and measurements. | `mem-b91a87a7e67613ba`; tag `WINDOWS_TESTS` |

### Map artifact

`PROVENANCE.md` is the map itself. It is committed on this branch in the same
commit as the `CREDITS.md` link and the documentation corrections. A file
cannot record its own commit hash; §8 gives the command that recovers it.

### Upstream files modified by the branch

**None.** The branch has no `M` or `D` entries against `origin/main`; all
upstream paths are byte-identical. The temporary README credit section was
removed and the root README was restored to upstream before the branch was
finalised. The Windows port lives in a separate crate and does not replace any
upstream component.

### Specific functions, modules and features

| Area | Code introduced | What it contributes | Brain record |
|---|---|---|---|
| Crate shape | `src/lib.rs`: `pub mod fibers`, `platform`, `scheduler`, `webserver`; target guard | Keeps the Windows implementation separate from upstream Linux crates; rejects non-Windows/non-x86_64 builds at compile time. | `mem-6bd854899703933e` |
| Fibers | `src/fibers.rs`: `FiberState`, `FiberReport`, `run`, `fiber_entry` | Creates Windows fibers with per-fiber stacks, round-robins them, reports switches/work/stack/RSS, catches panics before crossing a fiber boundary, and can inject a test-only panic. | `mem-6bd854899703933e`; `mem-c630320262ab0c06`; `mem-88b13ea6c9e4f95f` |
| Platform evidence | `src/platform.rs`: `MemorySnapshot`, `handle_count`, `memory_snapshot`, `WindowsVersion`, `version`, `TimerResolution` | Reads real NT version, process working set/peak and handle count through Win32; raises timer resolution for the scheduler and restores it on drop. | `mem-6bd854899703933e`; `mem-0a8f4a6c6738c2d9` |
| Scheduler | `src/scheduler.rs`: `WorkerState`, `SchedulerReport`, `run`, `worker_entry`, `shutdown`, `with_cleanup` | Creates suspended workers, resumes/suspends them on a quantum, records work/quanta, and bounds shutdown with one deadline; cleans up on partial construction and failures. | `mem-6bd854899703933e`; `mem-d0ecbd7881bedbe2`; `mem-c952b38ab8325d57` |
| HTTP server | `src/webserver.rs`: `ServerConfig`, `ServerReport`, `Counters::admit`, `serve`, `serve_listener`, `AdmissionGuard`, `worker`, `run_guarded_worker`, `worker_loop`, `handle_connection`, `response_for` | Native Winsock TCP server; hard `--requests` admission cap, panic boundary, 5-second request deadline, bounded oversized/incomplete requests, GET/HEAD responses, 400 handling. | `mem-6bd854899703933e`; `mem-0a8f4a6c6738c2d9`; `mem-41af59a1fedf291e`; `mem-c630320262ab0c06` |
| CLI binaries | `src/bin/lfi_fibers.rs`, `scheduler_preemptive.rs`, `webserver_winsock.rs` | User-facing experiment entry points with help text, argument parsing/defaults, and process exit status. | `mem-6bd854899703933e`; `mem-0a8f4a6c6738c2d9`; `mem-41af59a1fedf291e` |
| Instrumentation and tests | `tests/windows_native.rs`; unit tests in `fibers.rs` and `webserver.rs` | Windows version, fibers, default stacks, scheduler, repeated smoke, HTTP GET/HEAD, cap, oversized/incomplete/slow requests, client reset, bounded soak, extended ignored soak. | `mem-b91a87a7e67613ba`; `mem-c952b38ab8325d57`; `mem-0ec1d38ac7cad493`; `mem-94c7843f8b73f30d` |
| Build and toolchain | `build.ps1`, `Cargo.toml`, `rust-toolchain.toml`, `Cargo.lock` | gnullvm + bundled rust-lld by default; optional MSVC/sysroot; `-Test`/`-Release`; pinned Clippy/rustfmt toolchain; release profile and panic-boundary rationale. | `mem-9ed6a083cedd045f`; `mem-4d2f885324180c1c`; `mem-c630320262ab0c06` |
| Project documentation | `poc/windows-native/README.md` | Clearly scopes the port, maps upstream components to Windows equivalents, documents requirements, tests, soak procedure and honest limits without rewriting upstream docs. | `mem-6bd854899703933e`; `mem-9ed6a083cedd045f`; `mem-4d2f885324180c1c`; `mem-5c46298c08715339`; `mem-371642c99d63fd1f` |
| Attribution | `CREDITS.md`; root README unchanged | Keeps fork-specific credits separate from the original project documentation. | `mem-b7c20f92dd3f43dc`; `mem-c8316737c88cfb4d`; `mem-d7fe31544dfb854e`; `mem-371642c99d63fd1f` |

### Commit inventory

All hashes are relative to the upstream baseline `ee88d8a`:

| Commit | Author | Contribution | Brain record |
|---|---|---|---|
| `985be9cc25c5ec3e7519b5c81120af3858b9e78e` | WebScale Intelligence | Historical research/tag pass: 129 tag comments across 37 files, including upstream files. Superseded by later tag cleanup. | `mem-f6d5a5bd867de16e` |
| `350e99f8d446ca7d059f344fc12a0099ca61a93c` | Buffy/Codebuff | Added the native Windows x86_64 crate, its binaries, tests and initial README/build script. | `mem-6bd854899703933e`; `mem-9ed6a083cedd045f`; `mem-b91a87a7e67613ba` |
| `35ee1b66cb0ced2ac98c447c1a57cf59e50b8c44` | Buffy/Codebuff | Fixed HTTP semantics and added process-memory reporting. | `mem-0a8f4a6c6738c2d9` |
| `8a6a5aed16a4534f1d68b5265ac5d2ef4a5fddbe` | Buffy/Codebuff | Resolved failed-request budget accounting and rejected bad requests. | `mem-41af59a1fedf291e` |
| `39ceb26bfb53bf88a3a9096c1b6419183cceb019` | Buffy/Codebuff | Hardened scheduler shutdown and request validation. | `mem-d0ecbd7881bedbe2`; `mem-6c7a2f7cf150f589` |
| `a89a5750f6bf1565e3f350ba60c0dcac272b443b` | Buffy/Codebuff | Hardened lifecycle and added bounded soak coverage. | `mem-c952b38ab8325d57` |
| `4254d42c75d8cc4bde702d625aad082eef3a3b1c` | Buffy/Codebuff | Added panic recovery and bounded slow requests. | `mem-0ec1d38ac7cad493`; `mem-c630320262ab0c06` |
| `c95df41c4ef14b5d592652c62cde4ff12cc5341d` | Buffy/Codebuff | Kept fiber panic injection test-only. | `mem-88b13ea6c9e4f95f`; `mem-7451a25c8be19397` |
| `95c11442e33bc88edf58ed94f1f2a0abb4683f05` | Buffy/Codebuff | Added a temporary README credits section (later moved to `CREDITS.md`). | `mem-371642c99d63fd1f` |
| `629538e5f01089ddc059db0d1b6b5474f99817d2` | Buffy/Codebuff | Restored the root README to upstream byte-for-byte. | `mem-371642c99d63fd1f` |
| `92d9601e555f0cb75ed94408f9bf5acdaa21e99d` | Buffy/Codebuff | Added `CREDITS.md` as the separate attribution document. | `mem-371642c99d63fd1f`; `mem-b7c20f92dd3f43dc`; `mem-c8316737c88cfb4d`; `mem-d7fe31544dfb854e` |
| `d08da5b739f5285d35ae2a71833f01845b1faada` | Buffy/Codebuff | Removed tags from untouched upstream files; retained 12 tags in Windows files. | `mem-c4d41e1fdd3c7877`; `mem-f6d5a5bd867de16e` |
| `3e64fe72d768704f968d8571778e22e67c34b9b9` | Buffy/Codebuff | Replaced broad Windows tags with the seven scoped provenance comments. | `mem-c4d41e1fdd3c7877`; `mem-b7c20f92dd3f43dc`; `mem-5464f2248226bea8` |
| `49cfde1f57500be1bc68deab3a41d9458fe1efb4` | Buffy/Codebuff | Pinned the gnullvm toolchain and added `rust-toolchain.toml`; no new tag. | `mem-9ed6a083cedd045f` |
| this commit (`docs: publish provenance map and reconcile attribution`) | Buffy/Codebuff | Added this map, the `CREDITS.md` provenance link and execution history, the upstream-author naming, the Windows README path placeholder and the `build.ps1` MSVC tag reference; no upstream file. | `mem-b7c20f92dd3f43dc`; `mem-c8316737c88cfb4d`; `mem-d7fe31544dfb854e`; `mem-371642c99d63fd1f` |

A file cannot contain its own commit hash. The hash for this row is the commit
that adds `PROVENANCE.md`; recover it with
`git log -1 --format=%H -- PROVENANCE.md`.

### Memory mapping for contributions

Existing records are used where their subject matches. New records were created
where the repository had no appropriate record; their IDs are real Agentic Brain
IDs, not placeholders.

| Contribution/area | Brain record | Status |
|---|---|---|
| Upstream acquisition and baseline | `mem-44425054eb415438` | Replacement created for body privacy redaction; verified |
| Windows architecture, module split, backends | `mem-6bd854899703933e` | Existing; verified |
| Build/toolchain: build.ps1, Cargo, rust-toolchain, README build section | `mem-9ed6a083cedd045f` | Existing; verified, with stale MSVC summary noted below |
| Tests and measurements | `mem-b91a87a7e67613ba` | Existing; verified, with stale 4/4 snapshot noted below |
| Historical 129-tag pass | `mem-f6d5a5bd867de16e` | Existing; verified count; current refs point to this map, while the historical body retains the research metadata context |
| Whole-map coordination | `mem-b7c20f92dd3f43dc` | Created for this map |
| 16-file contribution inventory | `mem-5464f2248226bea8` | Created for this map |
| Attribution/licensing/open-evidence gaps | `mem-c8316737c88cfb4d` | Created for this map |
| MuroAXO independent organisation/tooling attribution | `mem-d7fe31544dfb854e` | Created for the 2026-12-06 clarification; coordinated with `mem-c8316737c88cfb4d` |
| HTTP semantics and process-memory fix (`35ee1b6`) | `mem-0a8f4a6c6738c2d9` | Created for this pass; exact commit record |
| Failed-request budget/validation (`8a6a5ae`) | `mem-41af59a1fedf291e` | Created for this pass; exact commit record |
| Scheduler shutdown/request validation (`39ceb26`) | `mem-d0ecbd7881bedbe2` | Created for this pass; exact commit record; related final-state record `mem-6c7a2f7cf150f589` |
| Lifecycle hardening/bounded soak (`a89a575`) | `mem-c952b38ab8325d57` | Created for this pass; exact commit record; related hardening result `mem-0ec1d38ac7cad493` |
| Fiber panic test-only (`c95df41`) | `mem-88b13ea6c9e4f95f` | Created for this pass; exact commit record; audit `mem-7451a25c8be19397` |
| Attribution documentation history (`95c1144`..`92d9601`) | `mem-371642c99d63fd1f` | Created for this pass; exact docs sequence |
| Tag cleanup (`d08da5b`, `3e64fe7`) | `mem-c4d41e1fdd3c7877` | Created for this pass; exact history |
| MSVC target with local rust-std (`build.ps1 -MsvcSysroot`) | `mem-4d2f885324180c1c` | Existing; early 4/4 MSVC snapshot, not the current suite |
| Windows 10 execution limitation | `mem-5c46298c08715339` | Existing; API baseline only, no execution claim |
| Related pre-existing Windows evidence | `mem-6c7a2f7cf150f589`, `mem-0ec1d38ac7cad493`, `mem-7451a25c8be19397`, `mem-94c7843f8b73f30d` | Existing; linked where the contribution matches |
| No dedicated record for `.gitignore` or `Cargo.lock`; documentation now has `mem-371642c99d63fd1f` | `mem-5464f2248226bea8`, `mem-9ed6a083cedd045f`, `mem-371642c99d63fd1f` | Aggregate/build/docs records cover these files; no separate atom is warranted for a generated lockfile or ignore rule |

The ref-normalization pass changed refs only and did not replace any record:
all 34 records that still carried workspace-relative refs had only their
`refs` normalized in place to repository-relative paths. Their IDs, titles,
bodies and authorship are unchanged. Seven new commit-level records were
created for uncovered contributions, in addition to the earlier map-governance
and attribution records. A separate body-redaction step superseded two records
whose bodies described the workspace layout; the sanitized replacement IDs are
linked in the baseline and ledger rows. No memory ID was fabricated.

The 16-file inventory record `mem-5464f2248226bea8` was created before this map
was committed and records the pre-map branch diff exactly. This map is the 17th
added file; the record's refs already point to it.

## 3. Provenance Tags

### Tag inventory (current and historical)

The repository has **12 scoped Windows tag identifiers** across 12 files: 7
current and 5 historical. The seven current markers are on line 1 with the
provenance comment on lines 2–3 (lines 2–4 where a second record is cited).
The five historical markers were on line 1 and
were removed by `3e64fe7`. No current tag exists in an upstream path.

| Tag | File and precise location | Contribution identified | Memory ID | Status |
|---|---|---|---|---|
| `WINDOWS_CARGO` | `poc/windows-native/Cargo.toml:1` | Generic crate metadata tag | none recorded | Historical; removed by `3e64fe7` |
| `DOC_WINDOWS_NATIVE` | `poc/windows-native/README.md:1` | Generic Windows documentation tag | none recorded | Historical; removed by `3e64fe7` |
| `WINDOWS_LFI_BIN` | `poc/windows-native/src/bin/lfi_fibers.rs:1` | Generic binary tag | none recorded | Historical; removed by `3e64fe7` |
| `WINDOWS_SCHEDULER_BIN` | `poc/windows-native/src/bin/scheduler_preemptive.rs:1` | Generic binary tag | none recorded | Historical; removed by `3e64fe7` |
| `WINDOWS_WEBSERVER_BIN` | `poc/windows-native/src/bin/webserver_winsock.rs:1` | Generic binary tag | none recorded | Historical; removed by `3e64fe7` |
| `WINDOWS_BUILD` | `poc/windows-native/build.ps1:1-4` | Branch-introduced build/toolchain path and linker handling | `mem-9ed6a083cedd045f`; `mem-4d2f885324180c1c` | Current; tag comment updated in this commit |
| `WINDOWS_FIBER_RUNTIME` | `poc/windows-native/src/fibers.rs:1-3` | Windows fiber backend, panic cleanup and reporting | `mem-6bd854899703933e` | Current |
| `WINDOWS_PORT` | `poc/windows-native/src/lib.rs:1-3` | Crate boundary for the native Windows port | `mem-6bd854899703933e` | Current |
| `WINDOWS_PLATFORM` | `poc/windows-native/src/platform.rs:1-3` | Win32 version/memory/handle/timer evidence layer | `mem-6bd854899703933e` | Current |
| `WINDOWS_SCHEDULER` | `poc/windows-native/src/scheduler.rs:1-3` | Pre-emptive Windows thread scheduler and shutdown | `mem-6bd854899703933e` | Current |
| `WINDOWS_WEBSERVER` | `poc/windows-native/src/webserver.rs:1-3` | Winsock HTTP backend, admission and panic handling | `mem-6bd854899703933e` | Current |
| `WINDOWS_TESTS` | `poc/windows-native/tests/windows_native.rs:1-3` | Test and measurement coverage | `mem-b91a87a7e67613ba` | Current |

**Current count: 7 tags in 7 files.** The current comments consistently say
“branch-introduced” and “informed by”; they do not claim that the Agentic Brain
or an AI model authored the code.

### Historical tag sets

| Commit | Tag inventory | Status |
|---|---|---|
| `985be9c` | 129 tags across 37 upstream files, including `README.md`, `do.sh`, guests, LFI, scheduler and ten-million-webservers; commit message says 130, actual count is 129 | Historical; upstream tags removed by `d08da5b` |
| `350e99f` | 12 generic Windows tags added; combined tree had 141 tags across 49 files (129 upstream + 12 Windows) | Historical; Windows tags superseded by `3e64fe7` |
| `d08da5b` | 12 tags across 12 Windows files after removing the 129 upstream tags | Historical; superseded by `3e64fe7` |
| `3e64fe7` | 7 scoped tags in 7 branch-added Windows files; generic tags removed from `Cargo.toml`, `README.md` and three binaries | Current baseline for the tag set |
| `49cfde1` | 7 tags unchanged; toolchain file added without a tag | Current |
| this commit | 7 tags unchanged; no new tag | Current |

The historical tag pass is recorded in `mem-f6d5a5bd867de16e` (“129 repository
tags + 24 document tags = 153 total”). The 129 repository tags are corroborated
here by `git grep`; the 24 document tags are outside this repository and are
not corroborated by it. At `985be9c`, 129 tags covered 37 upstream files.
`350e99f` added 12
generic Windows tags, so that combined tree had 141 tags across 49 files.
`d08da5b` removed the 129 upstream tags and retained the 12 Windows tags above;
`3e64fe7` reduced those 12 to the current seven. The final tree has no upstream
tag. If a provenance requirement applies to all history, `985be9c` remains a
historical residual even though the current tree is clean.

### Memory record descriptions

| Memory ID | Recorded title/summary | Relevance and caveat |
|---|---|---|
| `mem-44425054eb415438` | AI10M acquired at `ee88d8a`; six commits, main only, no tags/submodules/licence | Baseline evidence; supports upstream/licence findings |
| `mem-6bd854899703933e` | Windows native port architecture: fibers, preemptive thread scheduler, Winsock HTTP; Linux unchanged | Matches `WINDOWS_PORT`, `WINDOWS_FIBER_RUNTIME`, `WINDOWS_PLATFORM`, `WINDOWS_SCHEDULER`, `WINDOWS_WEBSERVER` |
| `mem-9ed6a083cedd045f` | Windows toolchain resolved with bundled rust-lld; gnullvm + rust-lld builds native Windows | Matches `WINDOWS_BUILD`; its summary predates the MSVC check and still says MSVC is “unavailable/untested” |
| `mem-b91a87a7e67613ba` | Windows port tests and measurements: 4/4 tests, 10k fibers, 5-thread scheduler, HTTP ok | Matches `WINDOWS_TESTS`; 4/4 is an early snapshot, not the current suite (3 unit, 13 active integration, 1 ignored soak) |
| `mem-f6d5a5bd867de16e` | 129 repository tags + 24 document tags = 153 total; count corrected | Historical tag count; do not read it as the current 7-tag inventory |
| `mem-b7c20f92dd3f43dc` | AI10M provenance map established | This map’s coordination record |
| `mem-5464f2248226bea8` | AI10M branch contribution inventory: 16 added, 0 upstream modified | Point-in-time record of the pre-map branch diff; this commit adds `PROVENANCE.md` as the 17th file and is not counted there |
| `mem-c8316737c88cfb4d` | Attribution and licensing verification gaps | Open-evidence record |
| `mem-d7fe31544dfb854e` | MuroAXO independent organisation attribution | Documentation decision for this clarification; no legal or ownership details asserted |
| `mem-0a8f4a6c6738c2d9` | Windows HTTP semantics and process memory at `35ee1b6` | Exact commit record; HEAD/GET/400 and memory reporting |
| `mem-41af59a1fedf291e` | Windows failed-request budget at `8a6a5ae` | Exact commit record; admission and bad-request handling |
| `mem-d0ecbd7881bedbe2` | Windows scheduler shutdown at `39ceb26` | Exact commit record; bounded cleanup and validation |
| `mem-c952b38ab8325d57` | Windows lifecycle and bounded soak at `a89a575` | Exact commit record; lifecycle tests and soak |
| `mem-88b13ea6c9e4f95f` | Fiber panic injection test-only at `c95df41` | Exact commit record; test seam confined to tests |
| `mem-371642c99d63fd1f` | Attribution documentation history `95c1144`..`92d9601` | Exact docs sequence; root README restored |
| `mem-c4d41e1fdd3c7877` | Provenance tag cleanup `d08da5b`/`3e64fe7` | Exact tag-history record |
| `mem-0ec1d38ac7cad493` | Windows hardening at `4254d42` | Existing result; 16-test/soak evidence |
| `mem-4d2f885324180c1c` | MSVC target verified with local rust-std | Existing evidence for `build.ps1 -MsvcSysroot`; early 4/4 snapshot, not the current suite |
| `mem-5c46298c08715339` | Windows 10 execution unavailable; API baseline only | Existing limitation evidence for README/tests; no Windows 10 execution claim |
| `mem-94c7843f8b73f30d` | Audit 1 defects fixed and regression-tested | Existing evidence for early HTTP/scheduler fixes and 8-test pass |
| `mem-c630320262ab0c06` | Panic strategy: unwind with explicit boundaries | Existing design record for fiber/HTTP panic boundaries |
| `mem-6c7a2f7cf150f589` | Final Windows port state at `39ceb26` | Existing result; later state check |
| `mem-7451a25c8be19397` | Final independent audit at `c95df41` | Existing audit; no known P0 defect |

### Record review ledger

The `webscale-intelligence` project contains **42 live records** at this pass.
Twenty-three are attached above. The other nineteen were reviewed and are not
attached to branch contribution entries because they document upstream
research, the WebScale assignment, tag-method investigation, or environment
limits rather than a change in the pre-map 16-file branch diff. They are listed so the
review is auditable and so silence is not mistaken for absence.

| Records reviewed, not attached | Scope | Why not attached |
|---|---|---|
| `mem-9c190cae04b937b1`, `mem-7539a2ba55ba58a1`, `mem-96b6c2adfbd9f58b`, `mem-ff7167fe4e855cbd`, `mem-171048ff0c4d090a` | WebScale assignment, research documentation and tag-method history | Describes the temporary research assignment and tag railway, not a branch code/doc contribution |
| `mem-10fb4d2ec5815b7e`, `mem-3867ba2e6753b096`, `mem-5dc8f1783f0bffaa`, `mem-dcf18e7d390ba61e` | WebScale iteration verification | Research-iteration evidence outside the branch diff; no code or repository contribution to attach |
| `mem-946f122ebbd8896e`, `mem-ca786d9f6b50ccf0` | Initial host/build limitations | Historical research-environment limits; not evidence of the branch’s native Windows build |
| `mem-48eb82fc022b9027`, `mem-54763b40c361f2da`, `mem-b512c6182ec503c1`, `mem-00eec4367ea8c272`, `mem-8ca900004d39dd87`, `mem-1a470e26aa4e301c`, `mem-adbb7652604e122e`, `mem-9352448f65dd8c84` | Upstream architecture and benchmark analysis | Describes the inherited Linux/AArch64 implementation; it is baseline context, not a fork contribution |

**Attached 23 + reviewed-not-attached 19 = 42 live records.** No record is
attached merely for count coverage; every attached ID is cited in a relevant
file, feature, tag or historical row above.

### Tag policy

A tag is current only when it is attached to a file and code section actually
introduced by this branch. Untouched upstream files must remain untagged.
Tag comments must cite an existing Brain record and say “informed by,” never
“authored by.” A commit that changes only a tag comment is not a new feature
contribution.

### Tag coverage and untagged branch files

The seven current tags cover the core runtime, toolchain and test boundaries.
The remaining branch-added files are metadata, documentation or CLI wrappers and
are linked through the records below rather than receiving duplicate generic
tags. No upstream file is tagged.

| Branch-added file | Current tag | Memory link / reason no tag |
|---|---|---|
| `poc/windows-native/build.ps1` | `WINDOWS_BUILD` | `mem-9ed6a083cedd045f`; `mem-4d2f885324180c1c` |
| `poc/windows-native/src/fibers.rs` | `WINDOWS_FIBER_RUNTIME` | `mem-6bd854899703933e`; `mem-88b13ea6c9e4f95f` |
| `poc/windows-native/src/lib.rs` | `WINDOWS_PORT` | `mem-6bd854899703933e` |
| `poc/windows-native/src/platform.rs` | `WINDOWS_PLATFORM` | `mem-6bd854899703933e`; `mem-0a8f4a6c6738c2d9` |
| `poc/windows-native/src/scheduler.rs` | `WINDOWS_SCHEDULER` | `mem-6bd854899703933e`; `mem-d0ecbd7881bedbe2` |
| `poc/windows-native/src/webserver.rs` | `WINDOWS_WEBSERVER` | `mem-6bd854899703933e`; `mem-41af59a1fedf291e` |
| `poc/windows-native/tests/windows_native.rs` | `WINDOWS_TESTS` | `mem-b91a87a7e67613ba`; `mem-94c7843f8b73f30d` |
| `CREDITS.md` | none—documentation | `mem-b7c20f92dd3f43dc`; `mem-c8316737c88cfb4d`; `mem-d7fe31544dfb854e`; `mem-371642c99d63fd1f` |
| `poc/windows-native/.gitignore` | none—build hygiene | `mem-5464f2248226bea8`; `mem-9ed6a083cedd045f` |
| `poc/windows-native/Cargo.lock` | none—generated lockfile | `mem-9ed6a083cedd045f`; `mem-5464f2248226bea8` |
| `poc/windows-native/Cargo.toml` | none—crate/build metadata | `mem-9ed6a083cedd045f`; `mem-c630320262ab0c06` |
| `poc/windows-native/README.md` | none—documentation | `mem-6bd854899703933e`; `mem-9ed6a083cedd045f`; `mem-4d2f885324180c1c`; `mem-5c46298c08715339`; `mem-371642c99d63fd1f` |
| `poc/windows-native/rust-toolchain.toml` | none—toolchain metadata | `mem-9ed6a083cedd045f` |
| `poc/windows-native/src/bin/lfi_fibers.rs` | none—CLI wrapper | `mem-6bd854899703933e`; `mem-0a8f4a6c6738c2d9` |
| `poc/windows-native/src/bin/scheduler_preemptive.rs` | none—CLI wrapper | `mem-6bd854899703933e`; `mem-0a8f4a6c6738c2d9` |
| `poc/windows-native/src/bin/webserver_winsock.rs` | none—CLI wrapper | `mem-6bd854899703933e`; `mem-41af59a1fedf291e` |

**Files requiring a new source tag: none.** The existing seven tags already
identify the meaningful runtime and test boundaries; adding tags to generated
or wrapper files would duplicate records and weaken the current policy.

## 4. AI and Tooling Attribution

This section separates ownership, implementation execution, model assistance,
tooling, memory, and upstream authorship. It does not treat any one role as a
substitute for another.

| Role | Attribution | Evidence and boundary |
|---|---|---|
| Upstream author/maintainer | **Artem Yarulin** (`artemyarulin`) | Six upstream commits and GitHub parent link; original README is unchanged. Not a fork contributor. |
| Fork ownership, direction, oversight | **PyroBuilds-cyber** | GitHub fork owner. This role is ownership/direction/review, not evidence of direct commit authorship; no branch commit is authored by this account. |
| Implementation work reflected in Git metadata | **Codebuff team** | 14 branch commits authored by `Buffy <noreply@codebuff.com>` with Codebuff co-author trailers: 13 through `49cfde1` plus this documentation commit. This is the actual commit execution identity visible in Git. |
| Model attribution (project-stated) | **DeepSeek V4.1 Flash** | Stated in `CREDITS.md` as the AI-assisted engineering model and in the project attribution. Repository metadata does not independently name the model; this row records the project's stated attribution, not an independently verified fact. See `mem-c8316737c88cfb4d`. |
| Independent agentic tooling organisation | **MuroAXO** | Stated in `CREDITS.md` as an independent organisation/entity, separate from PyroBuilds-cyber, the Codebuff team, and DeepSeek V4.1 Flash, that developed the in-house agentic tooling used during the workflow. MuroAXO is not credited with the original AI10M project or independent authorship of the Windows implementation. No repository evidence maps MuroAXO's tooling to Agentic Brain, Codebuff or the seven tags; see the gap record. The documentation decision is recorded in `mem-d7fe31544dfb854e`. |
| Persistent memory and provenance | **Agentic Brain** | The `webscale-intelligence` project holds 42 live records for this work; 23 are attached in this map, and 19 are reviewed research/assignment/environment records not tied to a branch contribution. It supplied the memory references used by the tags and this map. |
| Historical research/tagging identity | **WebScale Intelligence** | Author of `985be9c`, the 129-tag research pass; not the upstream author. `CREDITS.md` now records this historical execution identity without crediting it with ownership. |

### What must not be conflated

- **PyroBuilds-cyber** owns/directs the fork; Git does not show it as a commit
  author.
- **Codebuff team / Buffy** executed the branch commits; the team is not the
  upstream author. `CREDITS.md` records the execution identity without
  transferring ownership.
- **DeepSeek V4.1 Flash** is the model attribution; it is not the project owner
  and is not an independent author of the repository.
- **MuroAXO** is an independent organisation/entity and the developer of the
  in-house agentic tooling. It is not a PyroBuilds-cyber department or
  subsidiary, not an internal PyroBuilds product, not a Codebuff team member,
  not the DeepSeek model, and not an author of the original AI10M project or an
  independent author of the Windows implementation.
- **Agentic Brain** is the persistent memory/provenance system; it is not an
  author and does not replace the repository map.
- **Artem Yarulin** is the original upstream author/maintainer; the fork does
  not claim his work.

The root README remains upstream documentation. Fork-specific role attribution
is in `CREDITS.md`, this map, Git metadata, and the Brain records.

## 5. Historical Changes

| Change | Commit(s) | What happened | Why it matters |
|---|---|---|---|
| Historical upstream tag pass | `985be9c` (WebScale Intelligence) | Added 129 tag comments across 37 files, including untouched upstream files; commit message says 130. | It was a research/tagging pass, not an upstream code change. It is historical, not current provenance. |
| Upstream tag cleanup | `d08da5b` | Removed tags from untouched upstream files; retained 12 tags in the Windows files. | Enforced the rule that only branch-introduced code is tagged. |
| Scoped Brain provenance | `3e64fe7` | Reduced the tag set to seven and replaced generic tags on `Cargo.toml`, `README.md` and binaries with explicit provenance comments on the architecture/toolchain/test components. | Current seven-tag inventory. No upstream file is tagged. |
| Temporary README credits | `95c1144` | Added a fork credits section to the root README. | This was fork-added content, not upstream attribution; it was later relocated. |
| README restoration | `629538e` | Removed the temporary section and restored the root README byte-for-byte to upstream. | Preserves upstream documentation and original project presentation. |
| Separate credits document | `92d9601` | Added `CREDITS.md` with PyroBuilds-cyber, DeepSeek V4.1 Flash and MuroAXO. | Keeps fork attribution separate from the README. |
| Credits provenance link | this commit | Added a short `CREDITS.md` link to `PROVENANCE.md`, completing the public cross-reference without putting fork credits in the upstream README. | Makes the role/commit/memory evidence discoverable from the credits document. |
| MuroAXO attribution clarification | this commit | Updated `CREDITS.md` and this map to identify MuroAXO as an independent organisation/entity, separate from PyroBuilds-cyber, the Codebuff team and DeepSeek V4.1 Flash; credits MuroAXO for the in-house agentic tooling and explicitly excludes original AI10M and independent Windows authorship. | Applies the organisational distinction without inventing legal incorporation, ownership or corporate-structure details; no pre-existing history rewritten. |
| Memory provenance completion | this commit (map); Agentic Brain (records) | Added exact commit records for HTTP, admission, scheduler, lifecycle, test-seam, documentation and tag-cleanup contributions; attached them in the inventory, feature and commit tables. | Closes gaps without assigning unrelated IDs; distinguishes implementation, test, docs and tag records. |
| Record body privacy replacement | Agentic Brain (no Git commit) | Superseded the baseline and assignment records whose historical bodies described the workspace layout with sanitized replacements; linked the replacements above. | Removes workspace-layout content from live provenance while retaining the predecessors as addressable history. |
| Brain ref normalization | Agentic Brain (no Git commit) | Normalized refs on 34 records to repository-relative paths; IDs, titles and bodies unchanged. | Removes workspace prefixes from active provenance without replacing records or rewriting Git history. |
| Filesystem path privacy correction | this commit | Replaced the drive-letter placeholder in the Windows README and the workspace-level Brain CLI path in this map; verified branch-owned public tags/comments/docs for absolute paths and private identity markers. | Keeps published references project-relative; upstream guest paths remain flagged, not rewritten. |
| Toolchain selection | `49cfde1` | Added `poc/windows-native/rust-toolchain.toml` pinning `stable-x86_64-pc-windows-gnullvm` with Clippy/rustfmt. | Makes the documented GNU/LLVM Clippy command use the matching driver/std; no new provenance tag. |
| Tag count correction | `d08da5b` / audit | The historical pass is 129 tags, not the 130 claimed in the commit message. | The corrected count is recorded in `mem-f6d5a5bd867de16e` and this map. |
| Root README preservation | `629538e`, HEAD | The current root README hash is identical to upstream. | The original README was not overwritten by attribution work. |
| Final packaging | this commit | Staged and committed only the four branch-owned documentation/provenance files; verified no upstream path, ignored artifact or unrelated file, and no push and no pre-existing history rewritten. | Records the exact scope of the published provenance commit. |

No pre-existing or published commit was rewritten, amended, or authored
differently for this map. This packaging commit was finalized before
publication; earlier drafts exist only as unreferenced local reflog entries. It
adds the map and three documentation corrections, and does not modify an
upstream file, include an ignored build artifact, or rewrite pre-existing
history.

## 6. Outstanding Verification

These are known gaps, not silently corrected claims. Each has a linked Brain
record where applicable. Items 2, 3 and 6 are now recorded in `CREDITS.md`;
their residual evidence limits are stated here.

1. **Original licence/copyright:** No `LICENSE`, `LICENCE`, `COPYING`,
   `COPYRIGHT`, `NOTICE`, `AUTHORS`, or `CONTRIBUTORS` exists upstream or at
   HEAD. GitHub reports `license: null`; `poc/windows-native/Cargo.toml` says
   `NOASSERTION`. No original notice was removed, but licensing preservation
   cannot be positively verified. See `mem-c8316737c88cfb4d`.
2. **Original maintainer naming:** `CREDITS.md` now names **Artem Yarulin**
   and the parent repository `artemyarulin/AI10M`. That naming rests on Git
   author metadata and the GitHub parent link; no upstream file states an
   explicit copyright or maintainer notice. See `mem-c8316737c88cfb4d`.
3. **Human/implementation distinction:** All 15 branch commits relative to
   upstream except the historical tag pass are authored by
   `Buffy <noreply@codebuff.com>` with Codebuff co-author trailers; no branch
   commit is authored by PyroBuilds-cyber. `CREDITS.md` describes
   PyroBuilds-cyber as the owner responsible for direction, review and release,
   and records the commit identities separately in its “Repository history and
   execution” section. Ownership/direction/review is not the same as commit
   authorship; §4 states the distinction. See `mem-c8316737c88cfb4d`.
4. **Model attribution (project-stated):** The model name **DeepSeek V4.1
   Flash** appears in `CREDITS.md` and the project attribution, but no
   repository file or Agentic Brain record independently identifies the model
   used by the Codebuff team; the Brain records use `generic-agent`. This is a
   project-stated claim requiring confirmation, not an established repository
   fact. See `mem-c8316737c88cfb4d`.
5. **MuroAXO organisational/technical mapping:** `CREDITS.md` identifies
   MuroAXO as an independent organisation/entity that developed the in-house
   agentic tooling, separate from PyroBuilds-cyber, the Codebuff team and
   DeepSeek V4.1 Flash. The repository does not independently map MuroAXO's
   tooling to Agentic Brain, Codebuff or the seven tags, and it contains no evidence of
   legal incorporation, ownership or corporate structure. This map records the
   stated independent organisational role and tooling credit without inferring
   those details. The formal documentation decision is `mem-d7fe31544dfb854e`;
   the broader open-evidence record remains `mem-c8316737c88cfb4d`.
6. **Execution identities in CREDITS:** `CREDITS.md` now records the
   Codebuff/Buffy commit identity and the historical WebScale Intelligence tag
   pass in its repository-history section. Neither identity is credited with
   project ownership or upstream authorship.
7. **Historical upstream tags:** `985be9c` contains 129 tags in 37 files,
   including upstream files. The current HEAD has exactly seven tags in
   branch-added Windows files, and no upstream tag. If “no upstream tagging”
   applies to all reachable history rather than the final tree, the historical
   commit is a residual. Do not rewrite history to remove it.
8. **Stale memory snapshots:** `mem-9ed6a083cedd045f` was recorded before the
   MSVC check and still summarises MSVC as unavailable/untested; the later
   `mem-4d2f885324180c1c` records the verified MSVC target.
   `mem-b91a87a7e67613ba` records an early 4/4 test snapshot; the current tree
   has 3 unit tests, 13 active integration tests and 1 ignored extended soak
   (verified from the test sources). The tag comments are valid provenance
   references, not current measurements.
9. **No dedicated memory record:** There is no pre-existing record specific to
   `CREDITS.md`, root README attribution, `.gitignore`, or `Cargo.lock`. New
   records `mem-b7c20f92dd3f43dc`, `mem-5464f2248226bea8`, and
   `mem-c8316737c88cfb4d` cover the map/inventory/gaps; the documentation
   itself is published in this commit. Future work may split these records if
   needed.
10. **Fork main visibility:** The fork’s `main` is exactly upstream and has no
    `CREDITS.md` or `PROVENANCE.md`; all fork attribution is on the
    `webscale-intelligence/windows-support` branch. This is intentional branch
    isolation, but a reader browsing `main` sees no fork attribution.

11. **Historical memory refs:** All 42 live records now use only
    repository-relative refs (or no refs), and 34 records were normalized in
    place with IDs, titles and bodies unchanged. Two records whose bodies
    described the workspace layout were superseded by sanitized replacements;
    the predecessors remain addressable history and are not live or map-linked.
    This is an internal memory-hygiene item, not a public repository disclosure.
12. **Ignored build artifacts:** `poc/windows-native/target/` contains generated
    dependency files with local absolute paths. It is excluded by
    `poc/windows-native/.gitignore`, is not tracked, and is not published.
    It should not be committed or packaged.
13. **Upstream guest paths:** Upstream files contain guest home-directory and
    temporary-directory paths; they are existing upstream content, are not
    rewritten by this branch, and are flagged separately for maintainers.

## 7. Future Maintenance

For every new contribution:

1. **Identify the baseline.** Record the upstream commit (`git merge-base
   origin/main HEAD` or the documented upstream baseline) and the fork HEAD.
2. **Determine exact changes.** Run `git diff --name-status <baseline>..HEAD`
   and `git diff --stat`. Do not describe a file as changed unless Git reports
   it.
3. **Determine the responsible chain from evidence.** Use actual commit
   author/co-author metadata, not assumption. Record upstream author, fork
   owner/direction, Codebuff/Buffy execution, DeepSeek model attribution only
   when documented, MuroAXO as an independent organisation and its in-house
   tooling only when documented, and Agentic Brain memory separately.
4. **Update tags.** Tag only branch-introduced code. A current tag must cite an
   existing Brain ID and must not claim AI authorship. If the code is upstream,
   do not tag it.
5. **Update `PROVENANCE.md`.** Add the file/section, commit hashes, feature
   description, current/historical tag status, and Brain link. Never change the
   root README to add fork attribution.
6. **Update Agentic Brain.** Link the existing record if its subject matches;
   otherwise create a record with a verified/non-fabricated ID and state the
   gap. Do not rewrite old atoms to hide history.
7. **Verify.** Confirm `git grep -n '\[TAG[:]' HEAD` has no tags in upstream
   paths, confirm the root README hash against `origin/main`, confirm no source
   changes were attributed to upstream, and run the repository’s normal checks.
8. **Check path privacy.** Search every new tag, comment, document and memory
   record for drive letters, home directories, usernames, machine names,
   workspace paths and parent-directory references. Keep public references
   project-relative; do not reproduce ignored build artifacts.

### Maintenance commands

```sh
# Baseline and exact diff
git fetch origin
git merge-base origin/main HEAD
git diff --name-status origin/main..HEAD
git diff --stat origin/main..HEAD

# Current tags and upstream-tag guard
# The `[:]` class in the pattern keeps these examples from matching their own text.
git grep -n '\[TAG[:]' HEAD -- .
git grep -n '\[TAG[:]' HEAD -- README.md do.sh guests poc/lfi-runtime-minimal \
  poc/scheduler-raw-threads poc/ten-million-webservers

# Root README preservation
sha256sum README.md
git show origin/main:README.md | sha256sum

# Brain references (run with the configured Agentic Brain CLI)
agent-memory show <id>
```

### Record template

```text
Entry: <path or feature>
Baseline: <upstream commit> .. <fork commit>
Commit(s): <hashes>
Change: <what the fork introduced>
Tag: <TAG or none> (current/historical)
Brain: <existing ID or gap record>
Evidence: <git command/output or API>
```

## 8. Verification Record

At packaging, immediately before this commit:

- Parent HEAD: `49cfde1f57500be1bc68deab3a41d9458fe1efb4`
- Parent tree: `aa932b8799762cded79887ff43497709ae1b8d6a`
- Fork branch remote at `49cfde1`: same HEAD and tree
- Upstream `main`: `ee88d8a2a77b9b43ecd7b16c42a2fdfd3d3ee714`
- `git diff --name-status origin/main..49cfde1`: 16 additions, 0 modifications,
  0 deletions
- Root README: `518b82c734df7d0213ee08fc292155e76efc54e83bf35b2b5080cbc48e9596e3`
  (identical to `origin/main`)
- Current tags: 7 tags in 7 branch-added Windows files; no upstream tags
- Historical `985be9c`: 129 tags in 37 files (commit message says 130)
- Fork `main`: exactly upstream `ee88d8a`

This commit contains only `PROVENANCE.md`, `CREDITS.md`,
`poc/windows-native/README.md` and `poc/windows-native/build.ps1`. After it:

- `git diff --name-status origin/main..HEAD`: 17 additions, 0 modifications,
  0 deletions
- Current HEAD tree files: 56
- Branch commits relative to upstream: 15
- `git status --porcelain`: clean
- Current tags: 7 tags in 7 files; no upstream tag
- All 42 map memory IDs resolve in the `webscale-intelligence` Brain project;
  23 attached plus 19 reviewed-not-attached cover the 42 with no overlap
- Every commit, blob and tree hash cited in this map resolves in the local
  object database
- Root README: `518b82c734df7d0213ee08fc292155e76efc54e83bf35b2b5080cbc48e9596e3`
  (identical to `origin/main`)

A file cannot record the hash of the commit that contains it. The hash of this
packaging commit is recoverable with:

```sh
git log -1 --format=%H -- PROVENANCE.md
```

The Brain ref normalization changed 34 existing atoms in place; it did not
alter IDs, titles or bodies. Two workspace-layout bodies were separately
superseded by sanitized replacements; their predecessors remain addressable
history.

## 9. Filesystem Path Privacy

Every path in the branch-owned public provenance surface is project-relative:
`poc/windows-native/...`, `CREDITS.md`, `README.md` and `PROVENANCE.md`. The
source tag comments contain only the file's own project-relative location.

Corrections made in this pass:

- `poc/windows-native/README.md` used a drive-letter placeholder as an
  MSVC example. It now uses `<extracted-rust-std-sysroot>`; the placeholder
  was not a real user path, but its drive-letter form was removed.
- This map's maintenance command used a workspace-level Brain CLI path outside
  the repository root. It now uses the generic `agent-memory show <id>` command.
- Thirty-four Agentic Brain records had workspace-relative refs replaced in
  place with repository-relative refs; IDs, titles and bodies are unchanged.
- Two records with workspace-layout bodies were replaced by sanitized atoms
  (`mem-44425054eb415438`, `mem-9c190cae04b937b1`); the predecessors remain
  addressable history.
- No absolute local path, local username, machine name, workspace location or
  parent-directory reference remains in branch-owned tags, comments,
  `CREDITS.md`, `PROVENANCE.md`, build scripts or configuration comments.

Separate disclosures, not rewritten:

- Ignored `poc/windows-native/target/` build artifacts contain generated
  dependency files with local absolute paths. They are excluded by
  `poc/windows-native/.gitignore`, are not tracked and are not published.
- Upstream `poc/ten-million-webservers/init_vms.sh`, `run_client_vm.sh` and
  `run_server_vm.sh` contain guest home-directory and temporary-directory paths.
  These are existing upstream contents and remain untouched.
- The pre-correction branch history still contains the generic drive-letter
  placeholder in `poc/windows-native/README.md`; it was introduced in
  `350e99f` and is visible to history readers. It was a placeholder, not a real
  user path, and history is not rewritten. The committed file uses a neutral
  placeholder.

Agentic Brain records:

- All 42 live records resolve and now use only project-relative refs (or no
  refs); they contain no absolute drive paths, local usernames or machine names.
- The two superseded predecessors retain their original bodies as internal
  history; they are not live or map-linked. They are flagged in §6 as an
  internal hygiene item.

## Appendix A. Complete historical upstream tag index (`985be9c`)

All 129 tags below were introduced by `985be9c` in **upstream paths**.
They were generic research/concept tags, not current fork tags, and had no
Agentic Brain memory IDs. `d08da5b` removed every upstream tag; the current
tree has only the seven branch tags listed in §3. The commit message says 130;
the actual tag-marker line count is 129.

| # | Tag | File and precise location | Contribution / scope | Memory ID | Status |
|---:|---|---|---|---|---|
| 1 | `DOC_README` | `README.md:1` | Upstream documentation; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 2 | `VM_HARNESS` | `do.sh:2` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 3 | `VM_COMMAND` | `do.sh:11` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 4 | `VM_BOOT` | `do.sh:16` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 5 | `GUEST_BUILD` | `guests/Makefile:1` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 6 | `GUEST_ASM_BUILD` | `guests/Makefile:7` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 7 | `GUEST_C_BUILD` | `guests/Makefile:16` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 8 | `DOC_GUESTS` | `guests/README.md:1` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 9 | `GUEST_BUSY_LOOP` | `guests/busy_loop.s:1` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 10 | `GUEST_EXIT` | `guests/exit.s:1` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 11 | `GUEST_HELLO` | `guests/hello.s:1` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 12 | `GUEST_CRUNCHER` | `guests/number_cruncher.s:1` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 13 | `GUEST_CRUNCHER_C` | `guests/number_cruncher_duration.c:1` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 14 | `GUEST_CRUNCHER_WORK` | `guests/number_cruncher_duration.c:7` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 15 | `GUEST_CRUNCHER_TIMING` | `guests/number_cruncher_duration.c:16` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 16 | `GUEST_REPORTER` | `guests/reporter.s:1` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 17 | `GUEST_WAITER` | `guests/smallest_waiter.s:1` | ARM64 guest assembly; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 18 | `CARGO_LFI` | `poc/lfi-runtime-minimal/Cargo.toml:1` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 19 | `LFI_BUILD` | `poc/lfi-runtime-minimal/Makefile:1` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 20 | `LFI_GUEST_BYTES` | `poc/lfi-runtime-minimal/Makefile:21` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 21 | `LFI_RUNTIME_BUILD` | `poc/lfi-runtime-minimal/Makefile:39` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 22 | `LFI_LINKER_LAYOUT` | `poc/lfi-runtime-minimal/link.ld:1` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 23 | `LFI_RUNTIME` | `poc/lfi-runtime-minimal/main.rs:1` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 24 | `LFI_GUEST` | `poc/lfi-runtime-minimal/main.rs:17` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 25 | `LFI_HOST` | `poc/lfi-runtime-minimal/main.rs:72` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 26 | `LFI_SLOT_ARRAY` | `poc/lfi-runtime-minimal/main.rs:82` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 27 | `LFI_GATE` | `poc/lfi-runtime-minimal/main.rs:173` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 28 | `LFI_FINISH` | `poc/lfi-runtime-minimal/main.rs:175` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 29 | `LFI_HOST_SYSCALL` | `poc/lfi-runtime-minimal/main.rs:194` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 30 | `LFI_DISPATCH` | `poc/lfi-runtime-minimal/main.rs:211` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 31 | `LFI_MAIN` | `poc/lfi-runtime-minimal/main.rs:240` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 32 | `LFI_PANIC` | `poc/lfi-runtime-minimal/main.rs:313` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 33 | `TOOLCHAIN_LFI` | `poc/lfi-runtime-minimal/rust-toolchain.toml:1` | LFI runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 34 | `CARGO_RAW_SCHEDULER` | `poc/scheduler-raw-threads/Cargo.toml:1` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 35 | `DOC_RAW_SCHEDULER` | `poc/scheduler-raw-threads/README.md:1` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 36 | `RAW_SCHEDULER` | `poc/scheduler-raw-threads/src/main.rs:1` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 37 | `RAW_GUEST_ASM` | `poc/scheduler-raw-threads/src/main.rs:6` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 38 | `RAW_ENTER_GUEST` | `poc/scheduler-raw-threads/src/main.rs:73` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 39 | `RAW_TASK` | `poc/scheduler-raw-threads/src/main.rs:78` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 40 | `RAW_TASK_NEW` | `poc/scheduler-raw-threads/src/main.rs:86` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 41 | `RAW_WORKER` | `poc/scheduler-raw-threads/src/main.rs:97` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 42 | `RAW_WORKER_NEW` | `poc/scheduler-raw-threads/src/main.rs:107` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 43 | `RAW_TIMER` | `poc/scheduler-raw-threads/src/main.rs:120` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 44 | `RAW_ROUND_ROBIN` | `poc/scheduler-raw-threads/src/main.rs:157` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 45 | `RAW_SCHEDULER_LOOP` | `poc/scheduler-raw-threads/src/main.rs:165` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 46 | `RAW_SIGNAL_HANDLER` | `poc/scheduler-raw-threads/src/main.rs:183` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 47 | `RAW_SCHEDULER_MAIN` | `poc/scheduler-raw-threads/src/main.rs:208` | Raw-thread scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 48 | `CARGO_WEBSERVERS` | `poc/ten-million-webservers/Cargo.toml:1` | Dense-webserver build/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 49 | `DOC_DENSE_WEBSERVER` | `poc/ten-million-webservers/README.md:1` | Upstream documentation; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 50 | `BUILD_DPDK` | `poc/ten-million-webservers/build.rs:1` | Dense-webserver build/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 51 | `VM_PROVISION` | `poc/ten-million-webservers/init_vms.sh:2` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 52 | `VM_CREATE` | `poc/ten-million-webservers/init_vms.sh:48` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 53 | `VM_CONFIGURE` | `poc/ten-million-webservers/init_vms.sh:70` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 54 | `CLIENT_NETNS` | `poc/ten-million-webservers/init_vms.sh:118` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 55 | `SERVER_SCRIPT` | `poc/ten-million-webservers/init_vms.sh:140` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 56 | `KERNEL_CONFIG` | `poc/ten-million-webservers/kernel.config:1` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 57 | `KERNEL_AF_XDP` | `poc/ten-million-webservers/kernel.config:11` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 58 | `KERNEL_TUN` | `poc/ten-million-webservers/kernel.config:17` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 59 | `KERNEL_DPDK` | `poc/ten-million-webservers/kernel.config:21` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 60 | `CLIENT_LOAD` | `poc/ten-million-webservers/run_client_vm.sh:2` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 61 | `CLIENT_LISTENER_COUNT` | `poc/ten-million-webservers/run_client_vm.sh:7` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 62 | `CLIENT_URLS` | `poc/ten-million-webservers/run_client_vm.sh:13` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 63 | `SERVER_PROVISION` | `poc/ten-million-webservers/run_server_vm.sh:2` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 64 | `SERVER_BACKEND` | `poc/ten-million-webservers/run_server_vm.sh:6` | VM harness/configuration; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 65 | `DENSE_WEBSERVER` | `poc/ten-million-webservers/src/main.rs:1` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 66 | `WEBSERVER_GUEST_ASM` | `poc/ten-million-webservers/src/main.rs:3` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 67 | `GUEST_IO` | `poc/ten-million-webservers/src/main.rs:171` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 68 | `SYSCALL_GATE` | `poc/ten-million-webservers/src/main.rs:180` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 69 | `SYSCALL_DISPATCH` | `poc/ten-million-webservers/src/main.rs:197` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 70 | `SYSCALL_SOCKET` | `poc/ten-million-webservers/src/main.rs:222` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 71 | `SYSCALL_BIND` | `poc/ten-million-webservers/src/main.rs:231` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 72 | `SYSCALL_LISTEN` | `poc/ten-million-webservers/src/main.rs:243` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 73 | `SYSCALL_ACCEPT` | `poc/ten-million-webservers/src/main.rs:255` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 74 | `SYSCALL_RECVFROM` | `poc/ten-million-webservers/src/main.rs:267` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 75 | `SYSCALL_SENDTO` | `poc/ten-million-webservers/src/main.rs:292` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 76 | `SYSCALL_CLOSE` | `poc/ten-million-webservers/src/main.rs:303` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 77 | `WEBSERVER_MAIN` | `poc/ten-million-webservers/src/main.rs:312` | Dense-webserver runtime; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 78 | `NETWORK_TOPOLOGY` | `poc/ten-million-webservers/src/network.rs:1` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 79 | `NETWORK_RUN` | `poc/ten-million-webservers/src/network.rs:11` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 80 | `ANY_IP` | `poc/ten-million-webservers/src/network.rs:41` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 81 | `NETWORK_START` | `poc/ten-million-webservers/src/network.rs:46` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 82 | `AF_XDP_BACKEND` | `poc/ten-million-webservers/src/network_af_xdp.rs:1` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 83 | `AF_XDP_UMEM` | `poc/ten-million-webservers/src/network_af_xdp.rs:43` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 84 | `AF_XDP_RX` | `poc/ten-million-webservers/src/network_af_xdp.rs:103` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 85 | `AF_XDP_TX` | `poc/ten-million-webservers/src/network_af_xdp.rs:126` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 86 | `AF_XDP_DEVICE` | `poc/ten-million-webservers/src/network_af_xdp.rs:151` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 87 | `AF_XDP_START` | `poc/ten-million-webservers/src/network_af_xdp.rs:203` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 88 | `DPDK_C_SHIM` | `poc/ten-million-webservers/src/network_dpdk_custom.c:1` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 89 | `DPDK_FLUSH` | `poc/ten-million-webservers/src/network_dpdk_custom.c:20` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 90 | `DPDK_INIT` | `poc/ten-million-webservers/src/network_dpdk_custom.c:37` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 91 | `DPDK_RX` | `poc/ten-million-webservers/src/network_dpdk_custom.c:60` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 92 | `DPDK_TX` | `poc/ten-million-webservers/src/network_dpdk_custom.c:86` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 93 | `DPDK_TX_END` | `poc/ten-million-webservers/src/network_dpdk_custom.c:103` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 94 | `DPDK_CLOSE` | `poc/ten-million-webservers/src/network_dpdk_custom.c:114` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 95 | `DPDK_BACKEND` | `poc/ten-million-webservers/src/network_dpdk_custom.rs:1` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 96 | `DPDK_FFI` | `poc/ten-million-webservers/src/network_dpdk_custom.rs:10` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 97 | `DPDK_DEVICE` | `poc/ten-million-webservers/src/network_dpdk_custom.rs:40` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 98 | `DPDK_START` | `poc/ten-million-webservers/src/network_dpdk_custom.rs:97` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 99 | `DPDK_NET_ALTERNATE` | `poc/ten-million-webservers/src/network_dpdk_net.rs:1` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 100 | `DPDK_NET_EAL` | `poc/ten-million-webservers/src/network_dpdk_net.rs:14` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 101 | `TAP_BACKEND` | `poc/ten-million-webservers/src/network_tap.rs:1` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 102 | `TAP_START` | `poc/ten-million-webservers/src/network_tap.rs:7` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 103 | `TUN_BACKEND` | `poc/ten-million-webservers/src/network_tun.rs:1` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 104 | `TUN_START` | `poc/ten-million-webservers/src/network_tun.rs:7` | Dense-webserver network backend; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 105 | `DENSE_SCHEDULER` | `poc/ten-million-webservers/src/scheduler.rs:1` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 106 | `WEBSERVER_TASK` | `poc/ten-million-webservers/src/scheduler.rs:22` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 107 | `TASK_LAYOUT` | `poc/ten-million-webservers/src/scheduler.rs:30` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 108 | `TASK_RESUME` | `poc/ten-million-webservers/src/scheduler.rs:47` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 109 | `DENSE_LISTENER` | `poc/ten-million-webservers/src/scheduler.rs:60` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 110 | `DENSE_SOCKET_SET` | `poc/ten-million-webservers/src/scheduler.rs:82` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 111 | `DENSE_FLOW` | `poc/ten-million-webservers/src/scheduler.rs:99` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 112 | `CONNECTION_STAGE` | `poc/ten-million-webservers/src/scheduler.rs:108` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 113 | `DENSE_CONNECTION` | `poc/ten-million-webservers/src/scheduler.rs:118` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 114 | `DENSE_WORKER` | `poc/ten-million-webservers/src/scheduler.rs:125` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 115 | `DENSE_START` | `poc/ten-million-webservers/src/scheduler.rs:139` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 116 | `PACKET_INGRESS` | `poc/ten-million-webservers/src/scheduler.rs:169` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 117 | `DENSE_INGRESS` | `poc/ten-million-webservers/src/scheduler.rs:195` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 118 | `CONNECTION_ADVANCE` | `poc/ten-million-webservers/src/scheduler.rs:269` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 119 | `DENSE_DRIVE` | `poc/ten-million-webservers/src/scheduler.rs:362` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 120 | `DENSE_RUN_LOOP` | `poc/ten-million-webservers/src/scheduler.rs:380` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 121 | `DENSE_RUN_GUESTS` | `poc/ten-million-webservers/src/scheduler.rs:412` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 122 | `PACKET_IPV4` | `poc/ten-million-webservers/src/scheduler.rs:434` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 123 | `PACKET_ADAPTER` | `poc/ten-million-webservers/src/scheduler.rs:451` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 124 | `PACKET_EGRESS` | `poc/ten-million-webservers/src/scheduler.rs:466` | Dense-webserver scheduler; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 125 | `BASELINE_LIBC` | `poc/ten-million-webservers/webserver_libc.c:1` | Dense-webserver C baseline; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 126 | `BASELINE_LIBC_MAIN` | `poc/ten-million-webservers/webserver_libc.c:5` | Dense-webserver C baseline; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 127 | `BASELINE_RAW_SYSCALLS` | `poc/ten-million-webservers/webserver_raw_syscalls.c:1` | Dense-webserver C baseline; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 128 | `BASELINE_RAW_SYSCALL` | `poc/ten-million-webservers/webserver_raw_syscalls.c:15` | Dense-webserver C baseline; upstream concept tag | none recorded | Historical; removed by `d08da5b` |
| 129 | `BASELINE_RAW_MAIN` | `poc/ten-million-webservers/webserver_raw_syscalls.c:32` | Dense-webserver C baseline; upstream concept tag | none recorded | Historical; removed by `d08da5b` |

This index is intentionally complete but does not imply that these upstream
concepts were authored by the fork. It records only the historical tagging
operation and its cleanup.
