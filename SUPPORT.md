# Supporting AI10M

AI10M is a research project built around one deliberately extreme question: how
many Codex-CLI-style agent processes can a single machine host? The upstream
project, [`artemyarulin/AI10M`](https://github.com/artemyarulin/AI10M), explores
that question on Linux/AArch64 through three proof-of-concept stages — an LFI
runtime, a userland pre-emptive scheduler and a dense webserver — and documents
them in a three-part article series linked from its README.

This repository is the **PyroBuilds-cyber fork**. Its
[`webscale-intelligence/windows-support`](https://github.com/PyroBuilds-cyber/AI10M/tree/webscale-intelligence/windows-support)
branch carries a **Windows-native x86_64 implementation** of those ideas as a
separate Rust crate under
[`poc/windows-native/`](poc/windows-native/). It is an independent experiment,
not a port of the complete upstream implementation: the upstream ARM64/Linux
guests, the QEMU/HVF harness and the kernel-bypass network experiments remain
Linux-only and are unchanged.

This document explains what currently works, how to build and test it, how to
contribute, and the optional ways to support continued development: joining
Freebuff through the project's referral link, or a PayPal donation.
Neither is required to use, build or contribute to any of these projects.

## Ways to support this work

| Option | What it is | Cost |
| --- | --- | --- |
| **[Join Freebuff through the project link](https://freebuff.com/?ref=ref-ba357e65-d9a0-4255-adbc-3b503cf8cb0f&via=rewards_link)** | Use a free AI development environment; if your signup qualifies under Freebuff's referral rules, the maintainer may receive additional usage rewards | Free to start; paid plans optional |
| **[PayPal donation](#paypal-donations)** | A direct, voluntary contribution toward development, testing, maintenance and infrastructure | Whatever you choose |
| **Build, test and report** | Run the Windows crate on your hardware and report what breaks | Free, and the most useful thing for this branch |

## Current technical status

This is experimental research code. It is not production software, it has no
release process, and it makes no performance promises.

### What is implemented

The Windows crate re-implements the *ideas* of the three upstream PoCs on native
Windows APIs. Each backend is deliberately separate from the Linux crates so the
upstream code, tags and build contract stay intact.

| Upstream component | Windows implementation | What differs |
| --- | --- | --- |
| `lfi-runtime-minimal` (ARM64 Linux, 8-byte gate slots) | `lfi-fibers` | Each context is a Windows fiber with its own stack. This is a dense-context experiment, **not** an LFI sandbox, and it is not binary-compatible with the ARM64 guest. |
| `scheduler-raw-threads` (ARM64 signal-frame switch) | `scheduler-preemptive` | `CreateThread` plus `SuspendThread`/`ResumeThread` for pre-emptive round-robin. No ARM64 register frame is preserved. |
| `ten-million-webservers` (smoltcp + TAP/TUN/AF_XDP/DPDK) | `webserver-winsock` | Kernel TCP through Winsock with a worker pool. It preserves the HTTP response, not the user-space stack or kernel-bypass throughput. |
| QEMU/HVF harness and ARM64 guests | not ported | Windows x64 cannot execute the ARM64 guest assembly natively. A Windows ARM64 host and a separate ARM64 build would be required. |

### What has been built and tested

- Built and tested on **Windows 11 build `10.0.26300`**, x86_64.
- **Windows 10 was not executed separately.** The build uses APIs present on
  Windows 10 1507 and later, and the runtime reports the actual NT build, so
  Windows 10 support is by API level rather than by a test machine.
- The suite contains **13 integration tests and 3 unit tests**, plus one
  extended soak test that is ignored by default.
- The bounded soak runs 10 scheduler lifecycles, 10 fiber batches, 10 HTTP
  server start/stop cycles and 90 concurrent or failing connections, comparing
  process working set and handle count before and after.
- No upstream benchmark is reproduced by this port.

### Honest limits

- Fibers share one address space: no isolation, no syscall gate, no memory
  protection between contexts.
- The scheduler suspends and resumes OS threads; it is not the upstream raw
  ARM64 context switch and its overhead is not comparable.
- The webserver uses the Windows kernel TCP stack. It is not smoltcp, AF_XDP or
  DPDK, does not bypass the kernel, and makes no ten-million-connection claim.
- No DPDK, AF_XDP, TAP driver or administrator privileges are required — which
  also means those capabilities are absent.

The authoritative detail lives in
[`poc/windows-native/README.md`](poc/windows-native/README.md). Read it before
drawing conclusions from this summary.

## Build and experiment

The implementation is a standalone crate at
[`poc/windows-native/`](poc/windows-native/). It needs Windows 10 or Windows 11
on x86_64 and Rust with the `x86_64-pc-windows-gnullvm` target (Rust 1.99.1
provides it, including the bundled `rust-lld`). The default build does not need
Visual Studio.

The build entry point is
[`poc/windows-native/build.ps1`](poc/windows-native/build.ps1). From the
repository root:

```powershell
cd poc/windows-native
.\build.ps1 -Test
.\build.ps1 -Release
```

The script locates the linker through `rustc --print sysroot`, so it does not
hard-code a machine path. `-Msvc` selects `x86_64-pc-windows-msvc` and needs the
MSVC build tools, the MSVC Rust target, and a Developer PowerShell — or an
extracted sysroot passed with `-MsvcSysroot <path>`.

Run the three backends:

```powershell
.\target\x86_64-pc-windows-gnullvm\release\lfi-fibers.exe --fibers 10000 --rounds 4
.\target\x86_64-pc-windows-gnullvm\release\scheduler-preemptive.exe --threads 5 --duration-ms 250 --quantum-ms 2
.\target\x86_64-pc-windows-gnullvm\release\webserver-winsock.exe --bind 127.0.0.1:8080 --workers 4
```

A bounded webserver check, useful when you do not want a long-running process:

```powershell
Start-Process .\target\x86_64-pc-windows-gnullvm\release\webserver-winsock.exe `
  -ArgumentList '--bind','127.0.0.1:18080','--workers','2','--requests','1'
curl.exe -sS http://127.0.0.1:18080/
```

The expected body is `ok`. `HEAD` returns the same headers with no body, and a
request larger than 64 KiB receives `400 Bad Request`.

The soak suites are documented in the README and are worth running on new
hardware:

```powershell
$target = "x86_64-pc-windows-gnullvm"
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = "$(rustc --print sysroot)\lib\rustlib\x86_64-pc-windows-gnullvm\bin\rust-lld.exe"
cargo test --target $target --test windows_native bounded_soak_suite -- --nocapture --test-threads=1
cargo test --target $target --test windows_native extended_soak_suite -- --ignored --nocapture --test-threads=1
```

If you only want to read the code, start with
[`src/fibers.rs`](poc/windows-native/src/fibers.rs),
[`src/scheduler.rs`](poc/windows-native/src/scheduler.rs) and
[`src/webserver.rs`](poc/windows-native/src/webserver.rs); the three binaries
under `src/bin/` are thin CLI wrappers around them.

## Contributing

### Testing on your hardware

This is the highest-value contribution for a Windows port. Different Windows
builds, CPU generations and toolchain versions are exactly where a
native-API implementation breaks, and one machine cannot cover them.

A useful report includes:

- the Windows edition and NT build (`cmd /c ver`, or the build number from
  `winver`);
- the CPU model and whether it is x86_64 or ARM64;
- `rustc -V` and `rustup show` output, including whether the
  `x86_64-pc-windows-gnullvm` target is installed;
- the exact command you ran, and its full output — including the fiber/stack
  numbers, scheduler timing and webserver status codes where relevant;
- the `build.ps1` mode you used (default gnullvm, or `-Msvc`).

### Bug reports and compatibility problems

Report Windows-specific problems on this fork, since upstream does not carry the
Windows crate. The fork's GitHub issue tracker is the intended channel; if the
Issues tab is not available, record the same details in a pull request
description rather than dropping them. Upstream-only problems (the Linux PoCs,
the ARM64 guests, the published articles) belong on
[`artemyarulin/AI10M`](https://github.com/artemyarulin/AI10M).

Please do not report a difference as a bug before checking the
[honest limits](#honest-limits): fibers are not a sandbox, the scheduler is not
the ARM64 switch, and the webserver is not kernel-bypass networking. Those are
intended differences, not regressions.

### Feedback and design discussion

Critique of the approach is welcome: which of the three backends is worth
deepening, whether the fiber model can be made measurable, what a fair
comparison against the upstream numbers would require, and which Windows
facilities (job objects, I/O completion ports, `RtlCloneUserProcess`, Win32
fibers versus raw stack switching) are worth evaluating next.

### Code and documentation

Small, reviewable changes with a stated rationale are easiest to accept. Keep
the Windows crate separate from the Linux crates, do not modify upstream files
as part of a Windows change, keep the provenance tags and their comments intact,
and run `build.ps1 -Test` before opening a pull request. Documentation fixes —
including corrections to this file — are welcome.

### Following releases

There is no release train yet. Watch the repository and the
`webscale-intelligence/windows-support` branch for changes; the
[`PROVENANCE.md`](PROVENANCE.md) map records what each commit did and which
claims are verifiable from Git.

## Freebuff Desktop

[Freebuff](https://freebuff.com/) is an AI-powered development environment for
working with coding agents on your own projects. Freebuff Desktop is its main
application: you open a project folder and work with agents that read and change
files in it, rather than copying code in and out of a chat window.

What it provides, as documented by Freebuff:

- **Desktop applications for Windows, macOS and Linux**, with separate builds
  for ARM64 and for older x86_64 CPUs without AVX2.
- **Agents that inspect and modify project files**, with a review step before
  changes are kept.
- **Running commands, building, testing and debugging** through the agent loop —
  the agent reads, edits, runs checks and reports back.
- **Multiple agents in parallel**, each in its own workspace, so separate tasks
  do not contaminate each other's context.
- **Access to coding models without configuring your own API keys** — no key,
  card or model account is needed to start.
- **Resumable conversations and project instructions.** Threads persist, and a
  local chat can continue in Freebuff Cloud with its history copied. The agent
  can read project instruction files such as `AGENTS.md`; whether they are
  included is controlled by a setting that differs by client.
- **A wider ecosystem**: Freebuff Desktop, the browser workspace, Freebuff
  Cloud, the CLI (`npm install -g freebuff`), chat and mobile apps, all on one
  account.

### Free offering and optional plans

Freebuff is free to use and funded by ads rather than a subscription: no plan,
credit card or API key is required, the free allowance refreshes daily, and
sessions have unlimited messages with no monthly cap. Paid plans are **optional**
and add daily capacity and access to additional models. At the time of writing
the plans page lists Starter at $8/month ($75/year), Plus at $25/month
($235/year) and Pro at $60/month ($560/year); prices, allowances and model
access change, so check the official pages rather than relying on this summary.

This section describes Freebuff generally. It is not a claim that every feature
is free, and the paid tiers are not presented here as free.

Official links:

- Website and Desktop download: <https://freebuff.com/>
- Plans and allowances: <https://freebuff.com/plans>
- Documentation and getting started: <https://docs.freebuff.page/getting-started/>
- CLI: <https://freebuff.com/cli>

## Support continued development through Freebuff

You can support this work indirectly by joining Freebuff through the project's
referral link:

> **[Start with Freebuff →](https://freebuff.com/?ref=ref-ba357e65-d9a0-4255-adbc-3b503cf8cb0f&via=rewards_link)**

### What you get

Using that link signs you up for the same Freebuff service everyone else gets.
What supporters get from Freebuff:

- access to its free AI coding environment, with no card or API key;
- AI-assisted software development in a real project workspace;
- desktop-based project workflows on Windows, macOS or Linux;
- AI agents for coding, testing and debugging, including parallel agents;
- the wider Freebuff ecosystem — browser workspace, Cloud, CLI, chat and mobile;
- the ability to explore Freebuff's own referral programme from inside the
  product once you have an account.

The referral link does **not** grant extra credits, free sessions, Freebucks, a
signup bonus or any other special reward. Any benefit you receive from Freebuff
is the benefit available to ordinary Freebuff users; the link only tells Freebuff
who referred you.

### How the referral supports development

When someone joins through this link and then satisfies Freebuff's referral
eligibility and activation requirements, the referring developer may receive
additional rewards under Freebuff's referral programme. Depending on the account
and the programme's current rules, those rewards can take the form of additional
sessions or usage allowances.

Eligibility is decided by Freebuff, not by this project. At the time of writing
the rules require the new account to sign up with a GitHub account of a minimum
age and to actually use the service — creating an account alone is not enough —
and rewards are capped and subject to change. No fixed reward, amount or
approval is promised here.

This is **indirect support**: it is capacity to do development work, not money
paid to this project. It is not a donation, and nothing is transferred to the
maintainer as cash.

### How this can benefit more than one project

The development workflow that Freebuff supports is not limited to AI10M.
Additional development capacity helps with work across the other projects we
maintain or contribute to:

- knowledge and technical experience collected during development carries over
  to other codebases;
- research, debugging experience, architectural insight and reusable engineering
  knowledge can be applied wherever they are relevant;
- better development workflows make it easier to maintain, test and improve
  several projects rather than one;
- AI10M is one example of the open-source work that can benefit from this wider
  effort.

The projects this can apply to are listed under
[More Open-Source Projects](#more-open-source-projects): AI10M itself and
[Obscura Improved](https://github.com/PyroBuilds-cyber/obscura.improved).

Freebuff does not fund these repositories directly, and referral rewards are not
automatically distributed between projects. The accurate description is that
rewards may provide additional development capacity, while the knowledge gained
through that work can contribute to improvements across relevant projects.

## PayPal donations

If you would rather contribute directly than use Freebuff, this project accepts
voluntary PayPal donations. The QR code below is the project's donation code.

![PayPal donation QR code for AI10M](paypal/qr_code/donation_qr.webp)

Scan the code with the PayPal mobile app to open the donation option and choose
an amount. Donations are **entirely voluntary**. They help cover ongoing
development, testing on additional hardware and Windows builds, maintenance and
the infrastructure used for builds and experiments. Nothing about the project
depends on them: the code and documentation remain public either way.

The image is stored in the repository at
[`paypal/qr_code/donation_qr.webp`](paypal/qr_code/donation_qr.webp) and is
committed as supplied.

### If you cannot scan the code

The image is the canonical donation path. Decoded, it contains a PayPal-managed
link on `paypal.com` (`qrcodes/managed/61dbe85f-a49f-4401-93c0-4e45a68ca2c9`)
that is meant for the PayPal app; in a browser it currently redirects to
PayPal's mobile-app page rather than a checkout form. Because no browser-visitable
donation page has been verified, it is not published here as a clickable link.
Use the QR code with the PayPal app.

The payload has been decoded and checked in software; the app handoff itself has
not been tested on a physical device.

If the code cannot be scanned and you have no PayPal app, report it on the fork
(an issue where the tracker is enabled, otherwise a pull request description); a
verified browser-openable alternative will be added only once one actually
exists.

## More Open-Source Projects

AI10M is one project within a wider, evolving open-source development effort.
These are the repositories involved today:

- **AI10M** — <https://github.com/PyroBuilds-cyber/AI10M>. The Windows-native
  support work documented in this repository: three small Rust backends that
  bring the upstream dense-context, scheduling and webserver ideas to native
  Windows APIs, with tests and stated limits.
- **Obscura Improved** — <https://github.com/PyroBuilds-cyber/obscura.improved>.
  A fork of the Obscura headless browser engine, written in Rust for web
  scraping and AI-agent automation: real JavaScript through V8, Chrome DevTools
  Protocol support, and a drop-in replacement for headless Chrome with
  Puppeteer and Playwright. It is Apache-2.0 licensed, and its upstream is
  [`h4ckf0r0day/obscura`](https://github.com/h4ckf0r0day/obscura). Its scope is
  browser automation, not AI10M's process-density research; the projects are
  separate codebases with their own upstreams, scopes and histories.

Additional open-source projects and developments are planned and will be
announced as they become available.

If you are interested in the wider effort, follow these repositories, read the
work, report issues and contribute where it fits. Each repository documents its
own scope and limits; none of them should be read as promising the others'
features.

## Why participate

The arrangement is meant to be mutually useful without inventing benefits.

If you are curious about agentic development, Freebuff is a free way to try it
on your own projects — build, test and debug with agents, and compare
AI-assisted tools on real work. See [Freebuff Desktop](#freebuff-desktop) for
what it provides and what is free.

If you want to help AI10M specifically, the most valuable contributions are:

- **testing** the Windows implementation on your hardware;
- **reporting bugs and compatibility problems** with reproducible detail;
- **suggesting improvements** to the backends, tests or documentation;
- **contributing code and documentation**;
- **following future releases** and re-testing when the branch changes.

More testers means more Windows builds, CPU generations and configurations
covered. That is how a native port stops being "works on the author's machine"
and starts being reliable — the current Windows 10 support, for example, rests
on API-level reasoning rather than an actual Windows 10 run, which is exactly the
kind of gap an outside tester can close.

If you prefer direct support, the [PayPal donation](#paypal-donations) option
exists for that. Neither using Freebuff nor making a donation is a requirement
for using, building or contributing to any of these projects.

## Independence and attribution

AI10M is not sponsored, endorsed or maintained by Freebuff. Freebuff is a
development tool this project happens to use, and the referral link is an
ordinary referral arrangement available to its users.

AI10M is part of a broader open-source effort, but the projects do not all share
the same ownership, maintainers or funding arrangements. In particular:

- upstream AI10M was created and is maintained by **Artem Yarulin**; this fork
  does not claim authorship of that work;
- **PyroBuilds-cyber** owns and directs this fork and the Windows support work;
- commit execution, model assistance and independent agentic tooling are
  attributed separately, as recorded in [`CREDITS.md`](CREDITS.md);
- Obscura Improved is a separate fork with its own upstream and history.

The full attribution boundaries and the verifiable Git evidence behind them are
in [`CREDITS.md`](CREDITS.md) and [`PROVENANCE.md`](PROVENANCE.md).
