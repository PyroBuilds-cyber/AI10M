# AI10M Provenance Map

> **Upstream copy:** this map accompanies the documentation-only contribution to
> `artemyarulin/AI10M`. It describes the separate
> `PyroBuilds-cyber/AI10M` fork and its
> `webscale-intelligence/windows-support` branch at `8e81ab5`; it does not
> describe this upstream repository's `main` and does not add the Windows
> implementation to it. The fork's documentation
> [PR #1](https://github.com/PyroBuilds-cyber/AI10M/pull/1) merged at
> `bd16494b99b96b36e7bf5156078ec79f4f222f9e`; this upstream pull request adds
> only `SUPPORT.md`, `CREDITS.md`, this map and the donation QR code.

This is the human-readable, repository-level provenance map for the
`PyroBuilds-cyber/AI10M` fork, branch
`webscale-intelligence/windows-support`.

It complements, and does not replace, the Agentic Brain. The Brain remains the
persistent, searchable provenance store; this file is the reviewable index for
the repository. Memory IDs are linked, not invented. Where no appropriate
record exists, the gap is named below.

This revision is **map version 9**: the version-8 Qoder documentation pass,
committed locally as `928bbc3`, and this correction pass, which fixes the quoted
Qoder subject, discloses the missing Qoder-specific Brain record, removes
duplicated Freebuff Cloud wording, describes the Codebuff attribution accurately
and advances the map's counts and commit inventory.
It adds no new implementation evidence and changes no code, tag or upstream
file. The repeated per-record descriptions, contribution
mapping and review ledger are merged into one canonical record index in §3; tag
coverage is merged
into the §2 contribution table; the historical-changes table is consolidated
into §2 as a historical change log, with per-commit detail in the commit
inventory; path privacy is consolidated into §6. Every record, commit, blob,
tree, tag, attribution boundary and known limitation is retained, and the
complete historical tag index remains in Appendix A. The published packaging
commit remains `7becac463351d3b85269ff86824c5da782a62eee` and is unchanged.
Consolidation `56dba7b` and the remote-naming record `c34e1f2` were published to
the fork on 2026-12-06; the verified remote head was then
`c34e1f28575bf8324e41900be1fd00bd4396b857`. The support-documentation commit
`a82cc33`, the Qoder documentation pass `928bbc3` and this correction pass are
new local commits on top of them and are not pushed at the time of writing.

| Field | Value |
|---|---|
| Fork | `PyroBuilds-cyber/AI10M` |
| Branch | `webscale-intelligence/windows-support` |
| Upstream | `artemyarulin/AI10M` |
| Upstream baseline | `ee88d8a2a77b9b43ecd7b16c42a2fdfd3d3ee714` |
| Published fork HEAD (at map time) | `c34e1f28575bf8324e41900be1fd00bd4396b857` (verified 2026-12-06) |
| Map state (at `8e81ab5`) | Three documentation commits local (`a82cc33`, `928bbc3`, this correction pass); published head was `c34e1f2` |
| Map version | 9 |
| Last verified | 2026-12-06 |
| Map scope | Fork contributions relative to upstream; current branch and relevant history |
| Root README | Byte-for-byte identical to upstream; not modified by this map |

**Post-merge state (2026-12-07):** Fork PR #1 merged the three documentation
commits into `webscale-intelligence/windows-support` at merge commit
`bd16494b99b96b36e7bf5156078ec79f4f222f9e` (author **PyroLif Studio**). The
branch head is now `bd16494`, the fork-only history is **21 commits** relative
to `upstream/main`, and the merged tree is identical to `8e81ab5`. The
`c34e1f2` published-head value, the 20-commit count and the other `8e81ab5`
figures above are map-time values.

The map was verified from the actual Git object database, the published remote
branch, GitHub metadata, `CREDITS.md`, and the Agentic Brain records indexed in
§3. At this commit, the branch diff is **19 added files and no modified upstream
files**. The consolidation and remote-naming records changed only
`PROVENANCE.md`. The support-documentation commit `a82cc33` added `SUPPORT.md`
and the donation QR image and updated `CREDITS.md` and this map. The Qoder pass
`928bbc3` expanded `SUPPORT.md` and updated `CREDITS.md` and the map; this
correction pass adjusts the same three documents. These two passes change no
code or tags, modify no upstream file and rewrite no history.

### Authority and relationship to CREDITS

For provenance decisions, **this map is the repository-level authoritative
index**. `CREDITS.md` remains a separate attribution statement and source; it is
not silently rewritten by this map. Where `CREDITS.md` is incomplete or
ambiguous, the discrepancy is recorded in §6 rather than hidden. `CREDITS.md`
links to this map and uses the same role boundaries; both documents were
updated together in `7becac4`. `a82cc33` added a `SUPPORT.md` cross-reference
to `CREDITS.md`, and this pass extends that reference to both platforms, without
changing any attribution boundary. Future changes should keep the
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

- `README.md` local and `upstream/main` blob: `128b212986001f7461d6103df0371a79f9142ebb`
- `README.md` SHA-256: `518b82c734df7d0213ee08fc292155e76efc54e83bf35b2b5080cbc48e9596e3`
- `guests/README.md`: `6927ff2a37a3e03b06ef35eee54f46a770c542e7`
- `poc/scheduler-raw-threads/README.md`: `25effca7e29bd6360feed7055df886fd9519babc`
- `poc/ten-million-webservers/README.md`: `aa57fc053695d9d9edf1d4b82ec54dc543b77bd5`
- `git diff --name-status upstream/main..HEAD` reports only additions, never
  modifications or deletions of upstream files.
- Fork `main` and upstream `main` are the same commit.

**Original authorship:** preserved structurally in Git history, the GitHub
parent relationship, and the untouched upstream files. `CREDITS.md` names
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

Outside this section, no tracked file at HEAD contains the literal `Pyrolift`
string. This section uses the term only to reject a creation claim. The fork
owner account `PyroBuilds-cyber` has the GitHub display name `PyroLif Studio`
and company `PyroLif Expo`, but that is profile metadata, not a statement about original
authorship. The fork parent is `artemyarulin/AI10M`, the root README is
unchanged, and §5 separates Artem Yarulin's upstream authorship from the fork
roles. The fork does not imply that PyroLif/Pyrolift Studio created AI10M.

### Brain records for the baseline

- `mem-44425054eb415438` — AI10M acquired at `ee88d8a`; six commits, main only,
  no tags/submodules/licence; backup fsck clean.

## 2. Fork Contributions

### Inventory summary

| Metric | Value |
|---|---:|
| Upstream files inherited unchanged | 39 |
| Files added by the branch (at `8e81ab5`) | 19 |
| Upstream files modified by the branch | 0 |
| Current HEAD tree files (at `8e81ab5`) | 58 |
| Branch commits relative to upstream (at `8e81ab5`) | 20 |

The 20 branch commits include 19 implementation/documentation commits by
Buffy/Codebuff and one historical research/tagging commit by WebScale
Intelligence. The Codebuff commits are the 13 commits through `49cfde1`, the
packaging commit `7becac4`, consolidation `56dba7b`, the remote-naming record
`c34e1f2`, the support-documentation commit `a82cc33`, the Qoder documentation
pass `928bbc3`, and this correction pass, whose hash is recoverable with
`git log -1 --format=%H -- PROVENANCE.md` once committed. No upstream
commit was rewritten. The full commit inventory is in
[Commit inventory](#commit-inventory).

### Contribution inventory

All paths below are additions relative to `upstream/main`. “Added” is the commit
that introduced the path; “Later commits” lists material changes, including the
tag-only commit `3e64fe7` where applicable. Records are IDs in §3; tags are
current unless marked historical.

| Added file | Added | Later commits | Contribution | Tag | Records |
|---|---|---|---|---|---|
| `CREDITS.md` | `92d9601` | `7becac4`, `a82cc33`, `928bbc3`, this correction pass | Fork-specific attribution and acknowledgement document kept separate from the root README; records MuroAXO as an independent agentic-tooling organisation, names the upstream author, and records the commit execution identities. | none | `mem-b7c20f92dd3f43dc`; `mem-c8316737c88cfb4d`; `mem-d7fe31544dfb854e`; `mem-371642c99d63fd1f` |
| `PROVENANCE.md` | `7becac4` | `56dba7b`, `c34e1f2`, `a82cc33`, `928bbc3`, this correction pass | Human-readable repository-level provenance map (this document); links commits, tags, roles and records without changing the upstream README. | none | `mem-b7c20f92dd3f43dc`; `mem-5464f2248226bea8` |
| `SUPPORT.md` | `a82cc33` | `928bbc3`, this correction pass | Public onboarding and support document: project status and stated limits, build/test instructions, contribution paths, Freebuff Desktop and Qoder descriptions, both referral arrangements with their documented terms and official-source links, PayPal donation QR section and related projects. | none | `mem-20261206T180433-ffc2`; no Qoder-specific record (see §6 item 15) |
| `paypal/qr_code/donation_qr.webp` | `a82cc33` | — | Supplied PayPal donation QR image, committed byte-for-byte as supplied (SHA-256 `797cb3f6dcf65a761fa6434b134b2077e6fcc68871cbd4f92fe20caaf43e094f`); binary asset, no provenance tag. | none | `mem-20261206T180433-ffc2` |
| `poc/windows-native/.gitignore` | `350e99f` | — | Keeps the Windows build output out of Git (build hygiene). | none | `mem-5464f2248226bea8`; `mem-9ed6a083cedd045f` |
| `poc/windows-native/Cargo.lock` | `350e99f` | — | Dependency-free lockfile for the new crate (generated lockfile). | none | `mem-9ed6a083cedd045f`; `mem-5464f2248226bea8` |
| `poc/windows-native/Cargo.toml` | `350e99f` | `4254d42`, `3e64fe7` | Package, library, binaries, release profile, unwind requirement (crate/build metadata). | none | `mem-9ed6a083cedd045f`; `mem-6bd854899703933e`; `mem-c630320262ab0c06` |
| `poc/windows-native/README.md` | `350e99f` | `35ee1b6`, `8a6a5ae`, `39ceb26`, `a89a575`, `4254d42`, `3e64fe7`, `49cfde1`, `7becac4` | Windows port scope, build/test/run instructions, soak tests, honest limits; the MSVC sysroot example is now a placeholder rather than a drive-letter path. | none | `mem-6bd854899703933e`; `mem-9ed6a083cedd045f`; `mem-4d2f885324180c1c`; `mem-5c46298c08715339`; `mem-371642c99d63fd1f` |
| `poc/windows-native/build.ps1` | `350e99f` | `3e64fe7`, `7becac4` | Build/test entry point with gnullvm/rust-lld default and optional MSVC. | `WINDOWS_BUILD` | `mem-9ed6a083cedd045f`; `mem-4d2f885324180c1c` |
| `poc/windows-native/rust-toolchain.toml` | `49cfde1` | — | Pins `stable-x86_64-pc-windows-gnullvm` with `clippy` and `rustfmt` for driver/std consistency (toolchain metadata). | none | `mem-9ed6a083cedd045f`; `mem-b7c20f92dd3f43dc` |
| `poc/windows-native/src/bin/lfi_fibers.rs` | `350e99f` | `35ee1b6`, `3e64fe7` | `lfi-fibers` CLI (`--fibers`, `--rounds`, `--stack-bytes`); CLI wrapper. | none | `mem-6bd854899703933e`; `mem-5464f2248226bea8`; `mem-0a8f4a6c6738c2d9` |
| `poc/windows-native/src/bin/scheduler_preemptive.rs` | `350e99f` | `35ee1b6`, `3e64fe7` | `scheduler-preemptive` CLI (`--threads`, `--duration-ms`, `--quantum-ms`); CLI wrapper. | none | `mem-6bd854899703933e`; `mem-5464f2248226bea8`; `mem-0a8f4a6c6738c2d9` |
| `poc/windows-native/src/bin/webserver_winsock.rs` | `350e99f` | `35ee1b6`, `8a6a5ae`, `3e64fe7` | `webserver-winsock` CLI (`--bind`, `--workers`, `--requests`) and run/stop loop; CLI wrapper. | none | `mem-6bd854899703933e`; `mem-5464f2248226bea8`; `mem-41af59a1fedf291e` |
| `poc/windows-native/src/fibers.rs` | `350e99f` | `35ee1b6`, `a89a575`, `4254d42`, `c95df41`, `3e64fe7` | Windows fiber runtime, reporting, panic cleanup, test-only panic injection. | `WINDOWS_FIBER_RUNTIME` | `mem-6bd854899703933e`; `mem-c630320262ab0c06`; `mem-88b13ea6c9e4f95f` |
| `poc/windows-native/src/lib.rs` | `350e99f` | `35ee1b6`, `a89a575`, `3e64fe7` | Crate module boundaries and target guard. | `WINDOWS_PORT` | `mem-6bd854899703933e` |
| `poc/windows-native/src/platform.rs` | `350e99f` | `35ee1b6`, `a89a575`, `3e64fe7` | Win32 version, memory, handle and timer helpers. | `WINDOWS_PLATFORM` | `mem-6bd854899703933e`; `mem-0a8f4a6c6738c2d9` |
| `poc/windows-native/src/scheduler.rs` | `350e99f` | `35ee1b6`, `8a6a5ae`, `39ceb26`, `a89a575`, `3e64fe7` | Pre-emptive Windows thread scheduler and bounded shutdown. | `WINDOWS_SCHEDULER` | `mem-6bd854899703933e`; `mem-d0ecbd7881bedbe2`; `mem-c952b38ab8325d57` |
| `poc/windows-native/src/webserver.rs` | `350e99f` | `35ee1b6`, `8a6a5ae`, `a89a575`, `4254d42`, `3e64fe7` | Winsock HTTP server, admission cap, panic boundary, request deadlines. | `WINDOWS_WEBSERVER` | `mem-6bd854899703933e`; `mem-0a8f4a6c6738c2d9`; `mem-41af59a1fedf291e`; `mem-c630320262ab0c06` |
| `poc/windows-native/tests/windows_native.rs` | `350e99f` | `35ee1b6`, `8a6a5ae`, `39ceb26`, `a89a575`, `4254d42`, `3e64fe7` | 3 unit tests plus 13 active integration tests and 1 ignored extended soak; bounded soak and measurements. | `WINDOWS_TESTS` | `mem-b91a87a7e67613ba`; `mem-c952b38ab8325d57`; `mem-0ec1d38ac7cad493`; `mem-94c7843f8b73f30d` |

Files without a tag are documentation (root `README.md`, `CREDITS.md`,
`PROVENANCE.md`, `SUPPORT.md`, `poc/windows-native/README.md`); a binary asset
(`paypal/qr_code/donation_qr.webp`); build hygiene
(`poc/windows-native/.gitignore`); a generated lockfile
(`poc/windows-native/Cargo.lock`); crate/build and toolchain metadata
(`poc/windows-native/Cargo.toml`, `poc/windows-native/rust-toolchain.toml`);
or CLI wrappers (the three binaries under `poc/windows-native/src/bin/`). The
seven current tags cover the runtime, toolchain and test boundaries. No upstream
file is tagged, and no new tag is warranted.

### Map artifact

`PROVENANCE.md` is the map itself. It was committed on this branch in `7becac4`,
the same commit as the `CREDITS.md` link and the documentation corrections. The
consolidation and remote-naming records modified only the map. The
support-documentation commit `a82cc33` added the two files and updated
`CREDITS.md` and this map; the Qoder pass `928bbc3` updated `SUPPORT.md`,
`CREDITS.md` and the map, and this correction pass adjusts the same three
documents. A file cannot record its own commit hash; §8 gives the command
that recovers it.

### Upstream files modified by the branch

**None.** The branch has no `M` or `D` entries against `upstream/main`; all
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
| `7becac463351d3b85269ff86824c5da782a62eee` | Buffy/Codebuff | Added this map, the `CREDITS.md` provenance link and execution history, the upstream-author naming, the Windows README path placeholder and the `build.ps1` MSVC tag reference; no upstream file. No push occurred at packaging; published to the fork afterwards. | `mem-b7c20f92dd3f43dc`; `mem-c8316737c88cfb4d`; `mem-d7fe31544dfb854e`; `mem-371642c99d63fd1f` |
| consolidation `56dba7b` (`docs: consolidate provenance map`) | Buffy/Codebuff | Merged the record descriptions, mapping and ledger into the canonical §3 index; merged tag coverage into the §2 contribution table; moved path privacy into §6; kept the complete Appendix A. Documentation only; no code, tag, upstream file or evidence change. Local at the time; published to the fork on 2026-12-06. | `mem-b7c20f92dd3f43dc`; `mem-5464f2248226bea8`; `mem-371642c99d63fd1f` |
| this remote-naming record (`docs: record corrected remote naming`) | Buffy/Codebuff | Recorded the read-only pre-check, the applied `origin`/`upstream` swap, the push default, the branch tracking and the dry-run verification of both branches' push destinations in §8; updated the map's baseline refs to `upstream/main`. Documentation only; no code, tag, upstream file or evidence change. Local at the time; published to the fork on 2026-12-06. | `mem-b7c20f92dd3f43dc`; `mem-5464f2248226bea8` |
| `a82cc33820402d48475e2c2559c7ed400172c8ea` (`docs: add public support documentation`) | Buffy/Codebuff | Added `SUPPORT.md` and the supplied donation QR image, added the `SUPPORT.md` cross-reference to `CREDITS.md`, and corrected the publication state and file/commit counts in this map. Documentation and one binary asset; no code, tag or upstream file change. Local, not pushed at the time of writing. | `mem-20261206T180433-ffc2` |
| `928bbc309c2af26d3cedeeb01bb84e842ad7499c` (`docs: document Qoder support and referral terms`) | Buffy/Codebuff | Added the Qoder product, capability, plan and campaign sections to `SUPPORT.md`, extended the `CREDITS.md` cross-reference to both platforms, and advanced the map's counts, commit inventory and publication record. Documentation only; no code, tag or upstream file change. Local, not pushed at the time of writing. | no Qoder-specific record; `mem-20261206T180433-ffc2` predates this commit and does not mention Qoder (see §6 item 15) |
| this correction pass (`docs: correct Qoder provenance and support wording`) | Buffy/Codebuff | Corrected the quoted Qoder subject to the exact Git subject; disclosed that no Qoder-specific Brain record was found and cited the official campaign and pricing pages; removed duplicated Freebuff Cloud wording; specified the four-month GitHub account-age requirement; clarified that the Issues tab is currently disabled; and described the Codebuff co-author line accurately. Documentation only; no code, tag, upstream file, QR image or history change. Local, not pushed at the time of writing. | none; this correction records an evidence gap and does not create or alter a Brain record (see §6 item 15) |

A file cannot contain its own commit hash. The packaging row is the published
commit `7becac4`; the consolidation row is `56dba7b`; the remote-naming row is
`c34e1f2`; the support-documentation commit is `a82cc33`; and the Qoder
documentation pass is `928bbc3`. This correction pass is recoverable with
`git log -1 --format=%H -- PROVENANCE.md`, which returns the latest commit
touching this file until a later commit changes it.

### Historical changes, corrections and reversals

The commit inventory records each commit; this table records changes that
reversed or corrected earlier state, plus milestones whose scope or attribution
matters, and why. It is not a second commit list.

| Change | Commit(s) | What happened | Why it matters |
|---|---|---|---|
| Historical upstream tag pass and cleanup | `985be9c`, `d08da5b`, `3e64fe7` | Added 129 tags across 37 upstream files (commit message says 130), removed every upstream tag, then reduced the 12 Windows tags to seven scoped comments. | It was a research/tagging pass, not an upstream code change. Enforced branch-only tagging; the current tree has no upstream tag. `985be9c` remains a historical residual. |
| Attribution document history | `95c1144`, `629538e`, `92d9601`, `7becac4` | Added a temporary README credit section, restored the root README byte-for-byte, added `CREDITS.md`, and linked it to this map. | The README section was fork-added content, not upstream attribution, and was later relocated; this keeps fork credits out of upstream documentation and makes the evidence discoverable. |
| MuroAXO attribution clarification | `7becac4` | Identified MuroAXO as an independent organisation/entity, separate from PyroBuilds-cyber, the Codebuff team and DeepSeek V4.1 Flash; credited the in-house agentic tooling and excluded original AI10M and independent Windows authorship. | Applies the organisational distinction without inventing legal incorporation, ownership or corporate-structure details; no pre-existing history rewritten. |
| Memory provenance completion | `7becac4` (map); Agentic Brain | Added exact commit records for HTTP, admission, scheduler, lifecycle, test-seam, documentation and tag-cleanup contributions; linked them from the inventory, feature and commit tables in §2. | Closes gaps without assigning unrelated IDs; distinguishes implementation, test, docs and tag records. |
| Record body privacy replacement | Agentic Brain (no Git commit) | Superseded the baseline and assignment records whose historical bodies described the workspace layout with sanitized replacements (`mem-44425054eb415438`, `mem-9c190cae04b937b1`). | Removes workspace-layout content from live provenance; the predecessors remain addressable history. |
| Brain ref normalization | Agentic Brain (no Git commit) | Normalized refs on 34 records to repository-relative paths; IDs, titles and bodies unchanged. | Removes workspace prefixes from active provenance without replacing records or rewriting Git history. |
| Filesystem path privacy correction | `7becac4` | Replaced the drive-letter placeholder in the Windows README and the workspace-level Brain CLI path in this map; verified branch-owned public tags/comments/docs for absolute paths and private identity markers. | Keeps published references project-relative; upstream guest paths remain flagged, not rewritten. |
| Toolchain selection | `49cfde1` | Added `poc/windows-native/rust-toolchain.toml` pinning `stable-x86_64-pc-windows-gnullvm` with Clippy/rustfmt. | Makes the documented GNU/LLVM Clippy command use the matching driver/std; no new provenance tag. |
| Tag count correction | `d08da5b` / audit | The historical pass is 129 tags, not the 130 claimed in the commit message. | The corrected count is recorded in `mem-f6d5a5bd867de16e` and §4. |
| Root README preservation | `629538e`, HEAD | The current root README hash is identical to upstream. | The original README was not overwritten by attribution work. |

No pre-existing or published commit was rewritten, amended, or authored
differently for this map. `7becac4` was finalized before publication; earlier
drafts exist only as unreferenced local reflog entries. Consolidation `56dba7b`
and remote-naming `c34e1f2` are new commits on top of `7becac4`; they do not
amend, rebase or rewrite the published commit, and they were published to the
fork on 2026-12-06 by fast-forward.

### Record assignment and memory hygiene

Existing records are used where their subject matches. New records were
created only where the repository had no appropriate record; their IDs are real
Agentic Brain IDs, not placeholders. §3 is the single canonical index: 24
records are attached to branch evidence and 19 are reviewed but not attached.

The 16-file inventory record `mem-5464f2248226bea8` was created before this map
was committed and records the pre-map branch diff exactly. This map is the 17th
added file; the record's refs already point to it.

Seven commit-level records were created for previously uncovered
contributions: `mem-0a8f4a6c6738c2d9`, `mem-41af59a1fedf291e`,
`mem-d0ecbd7881bedbe2`, `mem-c952b38ab8325d57`, `mem-88b13ea6c9e4f95f`,
`mem-371642c99d63fd1f` and `mem-c4d41e1fdd3c7877`. The map-governance and
attribution records (`mem-b7c20f92dd3f43dc`, `mem-5464f2248226bea8`,
`mem-c8316737c88cfb4d`, `mem-d7fe31544dfb854e`) were created separately.

The ref-normalization pass changed refs only and did not replace any record: all
34 records that still carried workspace-relative refs had only their refs
normalized in place to repository-relative paths. Their IDs, titles, bodies and
authorship are unchanged. A separate body-redaction step superseded two records
whose bodies described the workspace layout: `mem-44425054eb415438` and
`mem-9c190cae04b937b1` are the sanitized replacements; the predecessors remain
addressable history and are not live or map-linked. No memory ID was
fabricated.

## 3. Provenance Record Index

The `webscale-intelligence` project contains **43 live records** at this pass.
Twenty-four are attached to branch evidence and nineteen were reviewed but are
not attached. This is the single canonical index: the contribution, feature and
commit tables in §2 cite IDs only; descriptions, roles and caveats live here.
IDs recur elsewhere in this map only as citations; this is their single description.
The IDs are real Agentic Brain IDs. No record is attached merely for count
coverage, and every attached ID is cited in a relevant file, feature, commit,
tag or historical row.

### Attached records (24)

| Record | Recorded title/summary | Evidence role and attachment | Caveat |
|---|---|---|---|
| `mem-44425054eb415438` | AI10M acquired at `ee88d8a`; six commits, main only, no tags/submodules/licence | Baseline; supports upstream and licence findings in §1. | Existing; verified; sanitized replacement for the body that described the workspace layout. |
| `mem-6bd854899703933e` | Windows native port architecture: fibers, preemptive thread scheduler, Winsock HTTP; Linux unchanged | Architecture; supports `WINDOWS_PORT`, `WINDOWS_FIBER_RUNTIME`, `WINDOWS_PLATFORM`, `WINDOWS_SCHEDULER`, `WINDOWS_WEBSERVER` and the feature table. | Existing; verified. |
| `mem-9ed6a083cedd045f` | Windows toolchain resolved with bundled rust-lld; gnullvm + rust-lld builds native Windows | Build/toolchain; supports `WINDOWS_BUILD`, `build.ps1`, `Cargo.toml`, `rust-toolchain.toml` and the README build section. | Existing; verified; summary predates the MSVC check and still says MSVC is “unavailable/untested”; `mem-4d2f885324180c1c` records the later check. |
| `mem-b91a87a7e67613ba` | Windows port tests and measurements: 4/4 tests, 10k fibers, 5-thread scheduler, HTTP ok | Tests; supports `WINDOWS_TESTS` and the instrumentation row. | Existing; verified; 4/4 is an early snapshot, not the current suite (3 unit, 13 active integration, 1 ignored soak). |
| `mem-f6d5a5bd867de16e` | Canonical counts corrected: 129 repository tags, 153 total | Historical 129-tag pass; supports §4 and Appendix A. | Existing; verified count; current refs point to this map, while the historical body retains the research metadata context; 24 document tags outside this repository are not corroborated; do not read as the current 7-tag inventory. |
| `mem-b7c20f92dd3f43dc` | AI10M provenance map established | Map coordination; supports `CREDITS.md`, `PROVENANCE.md`, `rust-toolchain.toml` and `7becac4`. | Created for this map. |
| `mem-5464f2248226bea8` | AI10M branch contribution inventory: 16 added, 0 upstream modified | 16-file contribution inventory; supports the pre-map diff and the map as the 17th file. | Created for this map; point-in-time record of the pre-map branch diff. |
| `mem-c8316737c88cfb4d` | AI10M attribution and licensing verification gaps | Open-evidence record; supports the licence, naming, model and ownership gaps in §5 and §6. | Created for this map; an evidence-gap record, not independent proof of the claims. |
| `mem-d7fe31544dfb854e` | MuroAXO independent organisation attribution | Documentation decision; supports the MuroAXO boundary in §5 and §6. | Created for the 2026-12-06 clarification; coordinated with the gap record; asserts no legal incorporation, ownership or corporate-structure details. |
| `mem-0a8f4a6c6738c2d9` | Windows HTTP semantics and process memory at `35ee1b6` | Exact commit record; supports HTTP GET/HEAD/400 behavior and process-memory reporting in `platform.rs` and `webserver.rs`. | Created for the packaging pass (`7becac4`). |
| `mem-41af59a1fedf291e` | Windows failed-request budget and validation at `8a6a5ae` | Exact commit record; supports admission and bad-request handling in `webserver.rs` and the Winsock CLI. | Created for the packaging pass (`7becac4`). |
| `mem-d0ecbd7881bedbe2` | Windows scheduler shutdown and request validation at `39ceb26` | Exact commit record; supports bounded cleanup and validation in `scheduler.rs`. | Created for the packaging pass (`7becac4`); related final-state record `mem-6c7a2f7cf150f589`. |
| `mem-c952b38ab8325d57` | Windows lifecycle hardening and bounded soak at `a89a575` | Exact commit record; supports lifecycle tests and bounded soak in `scheduler.rs` and the test suite. | Created for the packaging pass (`7becac4`); related hardening result `mem-0ec1d38ac7cad493`. |
| `mem-88b13ea6c9e4f95f` | Fiber panic injection made test-only at `c95df41` | Exact commit record; supports the test seam in `fibers.rs`. | Created for the packaging pass (`7becac4`); related audit `mem-7451a25c8be19397`. |
| `mem-371642c99d63fd1f` | AI10M attribution documentation history `95c1144`..`92d9601` | Exact documentation sequence; supports `CREDITS.md`, the temporary README credit and its restoration, and `7becac4`. | Created for the packaging pass (`7becac4`). |
| `mem-c4d41e1fdd3c7877` | Provenance tag cleanup `d08da5b` and `3e64fe7` | Exact tag-history record; supports §4 and the historical tag sets. | Created for the packaging pass (`7becac4`). |
| `mem-0ec1d38ac7cad493` | Windows hardening, panic recovery and soak evidence at `4254d42` | Hardening result; supports panic recovery, bounded slow requests and the 16-test/soak evidence. | Existing; verified. |
| `mem-4d2f885324180c1c` | MSVC target verified with local rust-std | MSVC evidence; supports `build.ps1 -MsvcSysroot` and the README MSVC section. | Existing; early 4/4 MSVC snapshot, not the current suite. |
| `mem-5c46298c08715339` | Windows 10 execution unavailable; API baseline only | Limitation; supports the README/tests Windows 10 boundary. | Existing; API baseline only, no execution claim. |
| `mem-94c7843f8b73f30d` | Audit 1 Windows defects fixed and regression-tested | Audit evidence; supports early HTTP/scheduler fixes and the 8-test pass. | Existing; early snapshot. |
| `mem-c630320262ab0c06` | Panic strategy: unwind with explicit fiber and HTTP worker boundaries | Design record; supports panic boundaries in `fibers.rs`, `webserver.rs` and `Cargo.toml`. | Existing; verified. |
| `mem-6c7a2f7cf150f589` | Final Windows port state `39ceb26` | Final-state evidence; supports the scheduler row and later state check. | Existing; verified. |
| `mem-7451a25c8be19397` | Final independent audit: Windows stage merge readiness and residual limits | Audit evidence; supports the test seam and final audit reference. | Existing; no known P0 defect. |
| `mem-20261206T180433-ffc2` | AI10M public support documentation and corrected publish record | Documentation and publication evidence; supports `SUPPORT.md`, the donation QR image, the `CREDITS.md` cross-reference and the corrected remote state in §8. | Created at 18:04:33 on 2026-12-06, before the support-documentation commit (`a82cc33`, 18:16:14); its body does not mention Qoder. It predates the Qoder pass (`928bbc3`, 18:42:08) and is **not** evidence for Qoder's product or campaign terms. See §6 item 15. It records what was verified, not independent proof of the PayPal destination or Freebuff's programme. |

### Reviewed records not attached (19)

These records were reviewed and are not attached to branch contribution entries
because they document upstream research, the WebScale assignment, tag-method
investigation, or environment limits rather than a change in the branch diff.
They are grouped by scope so the review remains auditable and silence is not
mistaken for absence.

| Records reviewed, not attached | Scope | Why not attached |
|---|---|---|
| `mem-9c190cae04b937b1` (assignment contract; sanitized replacement for the workspace-layout body), `mem-7539a2ba55ba58a1` (assignment complete), `mem-96b6c2adfbd9f58b` (final documentation and report complete), `mem-ff7167fe4e855cbd` (tag railway inspected), `mem-171048ff0c4d090a` (Brain-first sequence deviation) | WebScale assignment, research documentation and tag-method history | Temporary research assignment and workflow/tag-tooling history, not a branch code/doc contribution. |
| `mem-10fb4d2ec5815b7e` (Iteration 0001 snapshot verified), `mem-3867ba2e6753b096` (audit corrections and Iteration 0002 complete), `mem-5dc8f1783f0bffaa` (Iteration 0003 audit revisions verified), `mem-dcf18e7d390ba61e` (Iteration 0004 reference correction verified) | WebScale iteration verification | Research-iteration evidence outside the branch diff; no code or repository contribution to attach. |
| `mem-946f122ebbd8896e` (host cannot build AI10M PoCs), `mem-ca786d9f6b50ccf0` (build reproduction blocked by x86_64 host) | Initial host/build limitations | Historical research-environment limits; not evidence of the branch's native Windows build. |
| `mem-48eb82fc022b9027` (architecture and analysis documentation set), `mem-54763b40c361f2da` (runtime initialisation and execution lifecycle), `mem-b512c6182ec503c1` (isolation not demonstrated for untrusted guests), `mem-00eec4367ea8c272` (benchmarks author-reported; no raw data in repo), `mem-8ca900004d39dd87` (dense memory: 16-byte task plus 64+64-byte buffers), `mem-1a470e26aa4e301c` (raw scheduler: 2 ms SIGALRM pre-emption), `mem-adbb7652604e122e` (dense server: any-IP listeners, smoltcp, four backends), `mem-9352448f65dd8c84` (LFI execution model verified from source) | Upstream architecture and benchmark analysis | Describes the inherited Linux/AArch64 implementation; baseline context, not a fork contribution. |

### Coverage check

**Attached 24 + reviewed-not-attached 19 = 43 live records.** All 43 resolve in
the `webscale-intelligence` project; there are no live IDs outside this set and
no documentary ID that fails to resolve. The five deleted records in the
project are not live and are not map-linked. No record is attached merely for
count coverage.

## 4. Provenance Tags

### Tag inventory (current and historical)

The repository has **12 Windows tag identifiers** across 12 files: 7 current
scoped markers and 5 historical generic markers. The seven current markers are
on line 1 with the provenance comment on lines 2–3 (lines 2–4 where a second
record is cited). The five historical markers were on line 1 and were removed
by `3e64fe7`. No current tag exists in an upstream path.

| Tag | File and precise location | Contribution identified | Memory ID | Status |
|---|---|---|---|---|
| `WINDOWS_CARGO` | `poc/windows-native/Cargo.toml:1` | Generic crate metadata tag | none recorded | Historical; removed by `3e64fe7` |
| `DOC_WINDOWS_NATIVE` | `poc/windows-native/README.md:1` | Generic Windows documentation tag | none recorded | Historical; removed by `3e64fe7` |
| `WINDOWS_LFI_BIN` | `poc/windows-native/src/bin/lfi_fibers.rs:1` | Generic binary tag | none recorded | Historical; removed by `3e64fe7` |
| `WINDOWS_SCHEDULER_BIN` | `poc/windows-native/src/bin/scheduler_preemptive.rs:1` | Generic binary tag | none recorded | Historical; removed by `3e64fe7` |
| `WINDOWS_WEBSERVER_BIN` | `poc/windows-native/src/bin/webserver_winsock.rs:1` | Generic binary tag | none recorded | Historical; removed by `3e64fe7` |
| `WINDOWS_BUILD` | `poc/windows-native/build.ps1:1-4` | Branch-introduced build/toolchain path and linker handling | `mem-9ed6a083cedd045f`; `mem-4d2f885324180c1c` | Current; tag comment updated in `7becac4` |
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
| `7becac4` | 7 tags unchanged; packaging commit | Current; published |
| `56dba7b`, `c34e1f2`, `a82cc33`, `928bbc3` and this correction pass | 7 tags unchanged; no new tag | Current; `c34e1f2` published, `a82cc33`, `928bbc3` and this pass local |

The historical tag pass is recorded in `mem-f6d5a5bd867de16e` (“129 repository
tags + 24 document tags = 153 total”). The 129 repository tags are corroborated
here by `git grep`; the 24 document tags are outside this repository and are
not corroborated by it. At `985be9c`, 129 tags covered 37 upstream files.
`350e99f` added 12 generic Windows tags, so that combined tree had 141 tags
across 49 files. `d08da5b` removed the 129 upstream tags and retained the 12
Windows tags above; `3e64fe7` reduced those 12 to the current seven. The final
tree has no upstream tag. If a provenance requirement applies to all history,
`985be9c` remains a historical residual even though the current tree is clean.

### Tag policy

A tag is current only when it is attached to a file and code section actually
introduced by this branch. Untouched upstream files must remain untagged.
Tag comments must cite an existing Brain record and say “informed by,” never
“authored by.” A commit that changes only a tag comment is not a new feature
contribution.

### No additional tags

**Files requiring a new source tag: none.** The seven current tags already
identify the meaningful runtime, toolchain and test boundaries; adding tags to
generated or wrapper files would duplicate records and weaken the current
policy. No upstream file is tagged.

## 5. AI and Tooling Attribution

This section separates ownership, implementation execution, model assistance,
tooling, memory, and upstream authorship. It does not treat any one role as a
substitute for another.

| Role | Attribution | Evidence and boundary |
|---|---|---|
| Upstream author/maintainer | **Artem Yarulin** (`artemyarulin`) | Six upstream commits and GitHub parent link; original README is unchanged. Not a fork contributor. |
| Fork ownership, direction, oversight | **PyroBuilds-cyber** | GitHub fork owner. This role is ownership/direction/review, not evidence of direct commit authorship; no branch commit is authored by this account. |
| Implementation work reflected in Git metadata | **Codebuff team** | 19 branch commits authored by `Buffy <noreply@codebuff.com>` with a Codebuff co-author line in each commit message: the 13 commits through `49cfde1`, the packaging commit `7becac4`, consolidation `56dba7b`, remote-naming `c34e1f2`, the support-documentation commit `a82cc33`, the Qoder documentation pass `928bbc3`, and this correction pass. This is the actual commit execution identity visible in Git. |
| Model attribution (project-stated) | **DeepSeek V4.1 Flash** | Stated in `CREDITS.md` as the AI-assisted engineering model and in the project attribution. Repository metadata does not independently name the model; this row records the project's stated attribution, not an independently verified fact. See `mem-c8316737c88cfb4d`. |
| Independent agentic tooling organisation | **MuroAXO** | Stated in `CREDITS.md` as an independent organisation/entity, separate from PyroBuilds-cyber, the Codebuff team, and DeepSeek V4.1 Flash, that developed the in-house agentic tooling used during the workflow. MuroAXO is not credited with the original AI10M project or independent authorship of the Windows implementation. No repository evidence maps MuroAXO's tooling to Agentic Brain, Codebuff or the seven tags; see the gap record. The documentation decision is recorded in `mem-d7fe31544dfb854e`. |
| Persistent memory and provenance | **Agentic Brain** | The `webscale-intelligence` project holds 43 live records for this work; 24 are attached in §3, and 19 are reviewed research/assignment/environment records not tied to a branch contribution. It supplied the memory references used by the tags and this map. |
| Historical research/tagging identity | **WebScale Intelligence** | Author of `985be9c`, the 129-tag research pass; not the upstream author. `CREDITS.md` records this historical execution identity without crediting it with ownership. |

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

## 6. Outstanding Verification

These are known gaps, not silently corrected claims. Each has a linked Brain
record where applicable. Items 2, 3 and 6 are recorded in `CREDITS.md`; their
residual evidence limits are stated here. Item 15 records an evidence gap for
which no dedicated Brain record exists.

1. **Original licence/copyright:** No `LICENSE`, `LICENCE`, `COPYING`,
   `COPYRIGHT`, `NOTICE`, `AUTHORS`, or `CONTRIBUTORS` exists upstream or at
   HEAD. GitHub reports `license: null`; `poc/windows-native/Cargo.toml` says
   `NOASSERTION`. No original notice was removed, but licensing preservation
   cannot be positively verified. See `mem-c8316737c88cfb4d`.
2. **Original maintainer naming:** `CREDITS.md` names **Artem Yarulin** and the
   parent repository `artemyarulin/AI10M`. That naming rests on Git author
   metadata and the GitHub parent link; no upstream file states an explicit
   copyright or maintainer notice. See `mem-c8316737c88cfb4d`.
3. **Human/implementation distinction:** All 19 non-tag branch commits relative
   to upstream are authored by `Buffy <noreply@codebuff.com>` with a Codebuff
   co-author line in each commit message; the historical tag pass `985be9c` is
   authored by WebScale Intelligence. No branch commit is authored by PyroBuilds-cyber. `CREDITS.md` describes
   PyroBuilds-cyber as the owner responsible for direction, review and release,
   and records the commit identities separately in its “Repository history and
   execution” section. Ownership/direction/review is not the same as commit
   authorship; §5 states the distinction. See `mem-c8316737c88cfb4d`.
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
   tooling to Agentic Brain, Codebuff or the seven tags, and it contains no
   evidence of legal incorporation, ownership or corporate structure. This map
   records the stated independent organisational role and tooling credit
   without inferring those details. The formal documentation decision is
   `mem-d7fe31544dfb854e`; the broader open-evidence record remains
   `mem-c8316737c88cfb4d`.
6. **Execution identities in CREDITS:** `CREDITS.md` records the Codebuff/Buffy
   commit identity and the historical WebScale Intelligence tag pass in its
   repository-history section. Neither identity is credited with project
   ownership or upstream authorship.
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
   `CREDITS.md`, root README attribution, `.gitignore`, or `Cargo.lock`. The
   documentation history is `mem-371642c99d63fd1f`; aggregate/build/docs
   records cover the ignore rule and lockfile, and no separate atom is
   warranted for a generated lockfile or ignore rule. New records
   `mem-b7c20f92dd3f43dc`, `mem-5464f2248226bea8`, and
   `mem-c8316737c88cfb4d` cover the map/inventory/gaps; the documentation itself
   was published in `7becac4`; the consolidation, remote-naming and this
   documentation pass change the map and public documentation only.
   Future work may split these records if needed.
10. **Fork main visibility:** The fork's `main` is exactly upstream and has no
    `CREDITS.md` or `PROVENANCE.md`; all fork attribution is on the
    `webscale-intelligence/windows-support` branch. This is intentional branch
    isolation, but a reader browsing `main` sees no fork attribution.
11. **Historical memory refs:** All 43 live records now use only
    repository-relative refs (or no refs), and 34 records were normalized in
    place with IDs, titles and bodies unchanged. Two records whose bodies
    described the workspace layout were superseded by sanitized replacements;
    the predecessors remain addressable history and are not live or map-linked.
    The predecessors retain their original bodies as internal history. No
    verified absolute drive path, local username or machine name appears in the
    live records. This is an internal memory-hygiene item, not a public
    repository disclosure.
12. **Ignored build artifacts:** `poc/windows-native/target/` contains generated
    dependency files with local absolute paths. It is excluded by
    `poc/windows-native/.gitignore`, is not tracked, and is not published.
    It should not be committed or packaged.
13. **Upstream guest paths:** `poc/ten-million-webservers/init_vms.sh`,
    `run_client_vm.sh` and `run_server_vm.sh` contain guest home-directory and
    temporary-directory paths; they are existing upstream content, are not
    rewritten by this branch, and are flagged separately for maintainers.
14. **Historical README placeholder:** The pre-correction branch history still
    contains the generic drive-letter placeholder in
    `poc/windows-native/README.md`; it was introduced in `350e99f` and is
    visible to history readers. It was a placeholder, not a real user path, and
    history is not rewritten. The committed file uses the neutral
    `<extracted-rust-std-sysroot>` placeholder.
15. **Qoder evidence gap:** No Qoder-specific Agentic Brain record was found in
    the 43 live `webscale-intelligence` records or the reviewed project records.
    `mem-20261206T180433-ffc2` was created at 18:04:33 on 2026-12-06, before
    the support-documentation commit `a82cc33` (18:16:14); its body covers
    `SUPPORT.md`, the donation QR image, `CREDITS.md`, Freebuff and PayPal and
    does **not** mention Qoder. The Qoder pass `928bbc3` (18:42:08) therefore
    has no dedicated Brain record. Its product, plan and campaign statements
    are documentation-based, checked against Qoder's official pages on
    2026-12-06: <https://docs.qoder.com/events/invite-friends> (29 October 2026
    start, TBD end, 50/100/1,000 referrer Credits, 500 invitee Credits on first
    purchase, 30-day reward validity and 50-user cap) and
    <https://docs.qoder.com/account/pricing> (Free plan, Lite $10/month, Pro
    $20/month, Pro+ $60/month, Ultra $200/month and the eligible-new-user
    300-Credit two-week Pro trial). These terms are not independently reproduced
    or tested by this repository, and no Brain record, timestamp, benchmark or
    verification was fabricated to fill the gap. Qoder Credits are usage
    credits, not cash.

### Path privacy

Every path in the branch-owned public provenance surface is project-relative:
`poc/windows-native/...`, `CREDITS.md`, `README.md` and `PROVENANCE.md`. The
source tag comments contain only the file's own project-relative location.

Corrections made in the packaging pass:

- `poc/windows-native/README.md` used a drive-letter placeholder as an MSVC
  example. It now uses `<extracted-rust-std-sysroot>`; the placeholder was not
  a real user path, but its drive-letter form was removed.
- This map's maintenance command used a workspace-level Brain CLI path outside
  the repository root. It now uses the generic `agent-memory show <id>` command.
- The 34 in-place ref normalizations and the two sanitized body replacements
  are recorded in item 11. They changed refs/bodies only, not IDs, titles or
  authorship.
- No absolute local path, local username, machine name, workspace location or
  parent-directory reference remains in branch-owned tags, comments,
  `CREDITS.md`, `PROVENANCE.md`, build scripts or configuration comments.

The residual disclosures are items 11–14 and are not repeated here. In
particular, ignored `target/` artifacts and upstream guest paths remain
untracked and untouched, and the historical README placeholder is disclosed
rather than rewritten.

## 7. Future Maintenance

For every new contribution:

1. **Identify the baseline.** Record the upstream commit (`git merge-base
   upstream/main HEAD` or the documented upstream baseline) and the fork HEAD.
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
   description, current/historical tag status, and Brain link. Put any new
   record description in §3 and update the relevant association table
   (contribution, feature or commit) rather than duplicating it.
   Never change the root README to add fork attribution.
6. **Update Agentic Brain.** Link the existing record if its subject matches;
   otherwise create a record with a verified/non-fabricated ID and state the
   gap. Do not rewrite old atoms to hide history.
7. **Verify.** Confirm `git grep -n '\[TAG[:]' HEAD` has no tags in upstream
   paths, confirm the root README hash against `upstream/main`, confirm no source
   changes were attributed to upstream, and run the repository's normal checks.
8. **Check path privacy.** Search every new tag, comment, document and memory
   record for drive letters, home directories, usernames, machine names,
   workspace paths and parent-directory references. Keep public references
   project-relative; do not reproduce ignored build artifacts.

### Push target check

Before any future push, check `git remote -v`, `git branch -vv`,
`git config --local --get remote.pushDefault` and
`git push --dry-run --verbose`, and pass the intended remote explicitly. Since
the 2026-12-06 correction, `origin` is the fork and `upstream` is the canonical
repository; local `main` tracks `upstream/main`, this branch tracks
`origin/webscale-intelligence/windows-support`, and `remote.pushDefault` is
`origin`. A bare push therefore targets the fork from both branches; pushing to
the canonical repository requires naming `upstream` explicitly, and the fork
account has no write access there. The 2026-12-06 publication itself used the
explicit form `git push origin webscale-intelligence/windows-support` and was
verified against the remote afterwards. The historical hazard and the applied
correction are recorded in §8.

### Maintenance commands

```sh
# Baseline and exact diff
git fetch upstream
git merge-base upstream/main HEAD
git diff --name-status upstream/main..HEAD
git diff --stat upstream/main..HEAD

# Current tags and upstream-tag guard
# The `[:]` class in the pattern keeps these examples from matching their own text.
git grep -n '\[TAG[:]' HEAD -- .
git grep -n '\[TAG[:]' HEAD -- README.md do.sh guests poc/lfi-runtime-minimal \
  poc/scheduler-raw-threads poc/ten-million-webservers

# Root README preservation
sha256sum README.md
git show upstream/main:README.md | sha256sum

# Push target (read-only dry run)
git remote -v
git branch -vv
git config --local --get remote.pushDefault
git push --dry-run --verbose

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

Commands in this section use the current remote names, applied on 2026-12-06:
`upstream` is the canonical repository and `origin` is the fork. Earlier
snapshots verified the same objects when the canonical remote was named
`origin`.

At packaging:

- Parent HEAD: `49cfde1f57500be1bc68deab3a41d9458fe1efb4`
- Parent tree: `aa932b8799762cded79887ff43497709ae1b8d6a`
- Upstream `main`: `ee88d8a2a77b9b43ecd7b16c42a2fdfd3d3ee714`
- `git diff --name-status upstream/main..49cfde1`: 16 additions, 0 modifications,
  0 deletions
- Root README: `518b82c734df7d0213ee08fc292155e76efc54e83bf35b2b5080cbc48e9596e3`
  (identical to `upstream/main`)
- Current tags: 7 tags in 7 branch-added Windows files; no upstream tags
- Historical `985be9c`: 129 tags in 37 files (commit message says 130)
- Fork `main`: exactly upstream `ee88d8a`
- Fork branch remote immediately before publication: `49cfde1`, same HEAD and
  tree
- Packaging commit `7becac4`: tree
  `326bfd5d51c2c0b4f47ffcbaccb86fe5d0754510`, four files, published to the fork
  branch at the same HEAD and tree

The packaging commit contains only `PROVENANCE.md`, `CREDITS.md`,
`poc/windows-native/README.md` and `poc/windows-native/build.ps1`. After
packaging and before this consolidation:

- `git diff --name-status upstream/main..HEAD`: 17 additions, 0 modifications,
  0 deletions
- Tree files at this commit: 56
- Branch commits relative to upstream: 15
- Current tags: 7 tags in 7 files; no upstream tag
- All 42 map memory IDs resolve in the `webscale-intelligence` Brain project;
  23 attached plus 19 reviewed-not-attached cover the 42 with no overlap
- Every commit, blob and tree hash cited in the map resolves in the local
  object database
- Root README: `518b82c734df7d0213ee08fc292155e76efc54e83bf35b2b5080cbc48e9596e3`
  (identical to `upstream/main`)
- `git status --porcelain`: clean after packaging

At this consolidation:

- Parent HEAD: `7becac463351d3b85269ff86824c5da782a62eee` (published, unchanged)
- Parent tree: `326bfd5d51c2c0b4f47ffcbaccb86fe5d0754510`
- Consolidation `56dba7b` was local-only at that point and was not pushed then;
  the published fork head remained `7becac4` until the publish recorded below
- Consolidation `56dba7b` changes only `PROVENANCE.md`; no code, tag, upstream
  file, ignored artifact or remote configuration
- `git diff --name-status upstream/main..HEAD`: 17 additions, 0 modifications,
  0 deletions
- Tree files at this commit: 56
- Branch commits relative to upstream: 16 (15 Buffy/Codebuff, 1 WebScale
  Intelligence)
- Current tags: 7 tags in 7 files; no upstream tag
- All 42 map memory IDs resolve; 23 attached plus 19 reviewed-not-attached,
  with no overlap and no live ID outside the set
- Every commit, blob and tree hash cited in the map resolves in the local
  object database
- All internal section links and anchors were rechecked after restructuring
- All repository paths referenced by the map exist at the appropriate revision
- Root README: `518b82c734df7d0213ee08fc292155e76efc54e83bf35b2b5080cbc48e9596e3`
  (identical to `upstream/main`)
- Worktree clean after commit

At the remote-naming update:

- Parent HEAD: `56dba7b2012b2965a3d7f94255d9e1cc755833a3` (local-only)
- Parent tree: `22391c91cda91913507e05bc9d5f6343a8387b85`
- Read-only pre-check: no `upstream` remote, no `remote.upstream.*` config and
  no `refs/remotes/upstream` ref existed (`git remote`,
  `git config --local --get-regexp '^remote\.upstream\.'`,
  `git remote get-url upstream`, `git for-each-ref refs/remotes/upstream`)
- Remote names, tracking and push default applied as recorded under “Remote
  naming correction” below
- Both branches' push destinations dry-run verified: the fork on `main` and on
  this branch; an explicit `upstream` push is refused HTTP 403
- No real push was made in that pass; the fork branch head remained `7becac4`
  until the publish recorded below
- `git diff --name-status upstream/main..HEAD`: 17 additions, 0 modifications,
  0 deletions
- Tree files at this commit: 56
- Branch commits relative to upstream: 17 (16 Buffy/Codebuff, 1 WebScale
  Intelligence)
- Current tags: 7 tags in 7 files; no upstream tag
- Worktree clean after commit

A file cannot record the hash of the commit that contains it. The hash of the
packaging commit is `7becac4`; the hash of the consolidation is `56dba7b`; the
hash of the remote-naming record is `c34e1f2`, the public support-documentation
commit is `a82cc33`, and the Qoder documentation pass is `928bbc3`. This
correction pass is recoverable with:

```sh
git log -1 --format=%H -- PROVENANCE.md
```

The packaging commit was finalized before publication; earlier packaging drafts
exist only as unreferenced local reflog entries. Consolidation `56dba7b` and
remote-naming `c34e1f2` are new commits on top of `7becac4`; neither was amended
into the published commit, neither rebases nor rewrites published history, and
the publication recorded below was a fast-forward, not a force-push.

### Remote naming correction (applied 2026-12-06)

At consolidation, remote naming was unconventional: `origin` was upstream,
`pyro` was the fork; this branch tracked `pyro`, while local `main` tracked
`origin/main`. A bare `git push` on this branch was dry-run verified to target
the fork; a bare push from `main`, or an explicit `git push origin`, would have
targeted upstream. Consolidation `56dba7b` changed no remote name, URL, tracking
setting or push default.

After a read-only pre-check confirmed that no `upstream` remote,
`remote.upstream.*` config or `refs/remotes/upstream` ref already existed, the
recommended correction was applied:

- `origin` (upstream) renamed to `upstream`; `pyro` (fork) renamed to `origin`
- `remote.pushDefault` set to `origin`; `push.default` remains unset
- `main` tracks `upstream/main`; this branch tracks
  `origin/webscale-intelligence/windows-support`
- `git fetch upstream` refreshed the canonical remote; the four pre-existing
  remote-tracking refs were preserved under the new names (`upstream/HEAD`,
  `upstream/main`, `origin/main`, and this branch). A subsequent fetch
  materialised `origin/HEAD` as a symref to `origin/main`.

Verification after the change:

- `git remote -v`: `origin` is `PyroBuilds-cyber/AI10M.git`, `upstream` is
  `artemyarulin/AI10M.git`
- Bare `git push --dry-run --verbose` on `main`: targets the fork;
  `main -> main` is up to date
- Bare `git push --dry-run --verbose` on this branch, before this record's
  commit: targets the fork; `7becac4..56dba7b` was offered for
  `webscale-intelligence/windows-support`
- `git push --all --dry-run --verbose` on `main`: targets the fork and lists all
  three local branches, including `webscale-intelligence/research` as a new
  branch; `--all` remains a broad push and must not be used casually
- Explicit `git push upstream --dry-run --verbose`: selects the canonical
  repository but is refused with HTTP 403 for the fork account, which has no
  write access there
- No real push was made in that pass; the fork served `7becac4` on this branch
  until the publish recorded below

Consequences recorded for future maintenance: a bare `git fetch` follows each
branch's tracking (the fork for this branch, `upstream` for `main`), and scripts
naming `pyro` no longer resolve. `--mirror` remains destructive. The map's
baseline commands now use `upstream/main` and `git fetch upstream`.

### Publication and current remote state (applied 2026-12-06)

After the final checks and two independent audits, the two local documentation
commits were published with one explicit, non-broad push:

```sh
git push origin webscale-intelligence/windows-support
```

Output (exit 0):

```text
To https://github.com/PyroBuilds-cyber/AI10M.git
   7becac4..c34e1f2  webscale-intelligence/windows-support -> webscale-intelligence/windows-support
```

Verified after the push from `git ls-remote` and the GitHub REST API, two
independent transports:

- Fork branch head `c34e1f28575bf8324e41900be1fd00bd4396b857`; tree
  `8c5a6b8bbeaa93da282ff31d610727932defdec3`, identical to the local tip
- Range `7becac4..c34e1f2` is exactly two commits (`56dba7b`, `c34e1f2`):
  `ahead_by` 2, `behind_by` 0, one file changed (`PROVENANCE.md`, +428/−310)
- Pre-push baseline: fork branch `7becac4`, fork `main` `ee88d8a`, canonical
  `main` `ee88d8a`
- Fork `main` after the push: `ee88d8a2a77b9b43ecd7b16c42a2fdfd3d3ee714`,
  unchanged
- Canonical `artemyarulin/AI10M`: only `main` at `ee88d8a`; the feature branch
  does not exist there (HTTP 404) and a direct push is refused (HTTP 403)
- `webscale-intelligence/research` was not created on the fork; no `--all`,
  `--mirror`, tag push or force push was used; no pull request was opened
- Local worktree clean and level with the fork

`7becac4` remains byte-identical and an ancestor of the remote tip, so the
published packaging commit was not amended or rewritten.

At the public support documentation commit (`a82cc33`):

- Parent HEAD: `c34e1f28575bf8324e41900be1fd00bd4396b857` (published)
- Parent tree: `8c5a6b8bbeaa93da282ff31d610727932defdec3`
- `git diff --name-status upstream/main..HEAD`: 19 additions, 0 modifications,
  0 deletions
- Tree files at this commit: 58
- Branch commits relative to upstream: 18 (17 Buffy/Codebuff, 1 WebScale
  Intelligence)
- Current tags: 7 tags in 7 files; no upstream tag
- `a82cc33` is local and unpushed at the time of writing; the published head
  remains `c34e1f2` until it is separately authorized and pushed

At the Qoder documentation pass (`928bbc3`):

- Parent HEAD: `a82cc33820402d48475e2c2559c7ed400172c8ea` (local)
- Parent tree: `b020190c6d0fdcaeffcec8170dff09ef4a3d9d98`
- `git diff --name-status upstream/main..HEAD`: 19 additions, 0 modifications,
  0 deletions
- Tree files at this commit: 58
- Branch commits relative to upstream: 19 (18 Buffy/Codebuff, 1 WebScale
  Intelligence)
- Current tags: 7 tags in 7 files; no upstream tag
- No Qoder-specific Brain record was found; `mem-20261206T180433-ffc2`
  predates this commit and does not mention Qoder (see §6 item 15)
- This pass is local and unpushed at the time of writing; the published head
  remains `c34e1f2` until it is separately authorized and pushed
- These counts describe the historical Qoder commit, not the current tree; the
  current counts follow in the next block

At this correction pass:

- Parent HEAD: `928bbc309c2af26d3cedeeb01bb84e842ad7499c` (local)
- Parent tree: `c4dfa42f87968265418a57e1b8a9bb7dd3800750`
- `git diff --name-status upstream/main..HEAD`: 19 additions, 0 modifications,
  0 deletions
- Tree files at this commit: 58
- Branch commits relative to upstream: 20 (19 Buffy/Codebuff, 1 WebScale
  Intelligence)
- Changed paths relative to the parent: `CREDITS.md`, `PROVENANCE.md`,
  `SUPPORT.md`
- Current tags: 7 tags in 7 files; no upstream tag
- All 43 live records resolve; 24 attached plus 19 reviewed-not-attached, with
  no new record for this pass
- QR image `paypal/qr_code/donation_qr.webp` unchanged; SHA-256
  `797cb3f6dcf65a761fa6434b134b2077e6fcc68871cbd4f92fe20caaf43e094f`
- No code, tag or upstream file change; the published head remains `c34e1f2`
- These counts describe the current branch tree at this commit; the blocks above
  retain their own historical counts
- Worktree clean after commit

## Appendix A. Complete historical upstream tag index (`985be9c`)

All 129 tags below were introduced by `985be9c` in **upstream paths**.
They were generic research/concept tags, not current fork tags, and had no
Agentic Brain memory IDs. `d08da5b` removed every upstream tag; the current
tree has only the seven branch tags listed in §4. The commit message says 130;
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
