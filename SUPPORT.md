# Supporting the AI10M Windows contribution

AI10M is a research project built around one deliberately extreme question: how
many Codex-CLI-style agent processes can a single machine host? The upstream
project, [`artemyarulin/AI10M`](https://github.com/artemyarulin/AI10M), created
and maintained by Artem Yarulin, explores that question on Linux/AArch64 through
three proof-of-concept stages — an LFI runtime, a userland pre-emptive scheduler
and a dense webserver — documented in a three-part article series linked from
its README.

This contribution adds a **Windows-native x86_64 implementation** of those
ideas as a separate Rust crate under [`poc/windows-native/`](poc/windows-native/).
It was developed on the PyroBuilds-cyber fork's
[`webscale-intelligence/windows-support`](https://github.com/PyroBuilds-cyber/AI10M/tree/webscale-intelligence/windows-support)
branch. It is an independent experiment, not a port of the complete upstream
implementation: the upstream ARM64/Linux guests, the QEMU/HVF harness and the
kernel-bypass network experiments remain Linux-only and unchanged.

This page explains what currently works, how to build, test and contribute, and
the optional ways to support the PyroBuilds-cyber Windows-support effort: two AI
development platforms whose referral links may provide capacity to that fork, and
a voluntary PayPal donation to that fork. None of them is required to use, build
or contribute to any of these projects.

The support routes on this page benefit the PyroBuilds-cyber fork's Windows work
only. Artem Yarulin and upstream AI10M do not receive these referral rewards or
donations and have not endorsed them. See
[Independence and attribution](#independence-and-attribution).

## Ways to support this work

| Option | What it is | Cost |
| --- | --- | --- |
| **[Join Freebuff through the project link](https://freebuff.com/?ref=ref-ba357e65-d9a0-4255-adbc-3b503cf8cb0f&via=rewards_link)** | Use a free AI development environment; if your signup qualifies under Freebuff's referral rules, PyroBuilds-cyber (the fork owner) may receive additional usage rewards | Free to start; paid plans optional |
| **[Join Qoder through the project link](https://qoder.com/activities?referral_code=EkK0VZZRZz9fGSCzemIV2N20ii0RCeCA)** | Use an agentic coding platform; a qualifying first subscription can produce Credits for both sides under Qoder's campaign terms | Free tier and trial; paid plans optional |
| **[PayPal donation](#paypal-donations)** | A direct, voluntary contribution to the PyroBuilds-cyber Windows-support effort (not upstream AI10M) for development, testing, maintenance and infrastructure | Whatever you choose |
| **Build, test and report** | Run the Windows crate on your hardware and report what breaks | Free, and the most useful thing for this branch |

## Why this work needs support

Upstream AI10M is unfunded research code. The Windows-support branch in the
PyroBuilds-cyber fork is maintained in spare time,
and the costs are ordinary but real: machines and Windows installations to test
against, build and experiment infrastructure, and the hours spent writing code,
tests, documentation and reviews. Testing a native port is the expensive part —
one machine covers one Windows build, one CPU generation and one toolchain
combination.

Donations to the fork help pay for that capacity, and referral rewards can add
usage capacity for the tools used to build and test. Support is not tied to
influence over the fork's technical direction, and access is not gated: the code,
tests and documentation remain public regardless of whether anyone uses a
referral link or donates.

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

- Native **x86_64** Rust implementation, built and tested on **Windows 11 build
  `10.0.26300`**.
- **Windows 10 was not executed separately.** The build uses APIs present on
  Windows 10 1507 and later, and the runtime reports the actual NT build, so
  Windows 10 support is by API level rather than by a test machine.
- Default build target `x86_64-pc-windows-gnullvm`, with `rust-lld` from the
  Rust sysroot. **No Visual Studio requirement** for the default build.
- **No DPDK, AF_XDP or TAP driver requirement**, and **no administrator
  privileges** for the documented default workflows.
- The suite contains **13 integration tests and 3 unit tests**, plus one
  extended soak test that is ignored by default.
- The bounded soak runs 10 scheduler lifecycles, 10 fiber batches, 10 HTTP
  server start/stop cycles and 90 concurrent or failing connections, comparing
  process working set and handle count before and after.
- **No upstream benchmark is reproduced** by this port.

### Honest limits

- Windows fibers are **not** the upstream Linux LFI runtime, and the fiber
  experiment is **not** an LFI sandbox.
- Fibers share one address space: no memory isolation, no syscall gate and no
  memory protection between contexts.
- The scheduler suspends and resumes OS threads; it is **not** the upstream
  ARM64 signal-frame switching implementation and its overhead is not
  comparable.
- The webserver uses the Windows kernel TCP stack. It is **not** smoltcp,
  AF_XDP or DPDK, does not bypass the kernel, and makes **no ten-million
  connection claim**.
- QEMU/HVF harnesses and ARM64 guests are not ported.

The authoritative detail lives in
[`poc/windows-native/README.md`](poc/windows-native/README.md). Read it before
drawing conclusions from this summary.

## Build and experiment

The implementation is a standalone crate at
[`poc/windows-native/`](poc/windows-native/). It needs Windows 10 or Windows 11
on x86_64 and Rust with the `x86_64-pc-windows-gnullvm` target (Rust 1.99.1
provides it, including the bundled `rust-lld`).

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

Report Windows-specific problems in the repository where you obtained the
Windows crate. If this contribution has not been merged yet, use the
PyroBuilds-cyber fork's GitHub issue tracker; if the Issues tab is unavailable,
record the same details in a pull request description rather than dropping them.
Upstream-only problems (the Linux PoCs, the ARM64 guests, the published
articles) belong on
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

There is no release train yet. Watch the repository for changes; the
[`PROVENANCE.md`](PROVENANCE.md) map records what each commit did and which
claims are verifiable from Git.

## Freebuff Desktop

[Freebuff](https://freebuff.com/) is an AI-powered development environment for
working with coding agents on your own projects. Freebuff Desktop is one of the
ways to use it: a desktop application where you open a project folder and work
with agents that read and change files in it, rather than copying code in and
out of a chat window. Freebuff also offers Cloud (a browser workspace), a CLI
and iOS/Android apps.

What it provides, as documented by Freebuff:

- **Desktop applications for Windows, macOS and Linux**, with separate builds
  for ARM64 and for older x86_64 CPUs without AVX2.
- **Agents that inspect, create and modify project files**, with edits applied
  directly in the workspace and shown as diffs you can review, accept or revert.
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
- **A wider ecosystem**: Freebuff Desktop, Freebuff Cloud (a browser workspace),
  the CLI (`npm install -g freebuff`), and the iOS and Android apps, all on one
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

## Supporting development through Freebuff

You can support the fork's Windows work indirectly by joining Freebuff through the
fork's referral link:

> **[Start with Freebuff →](https://freebuff.com/?ref=ref-ba357e65-d9a0-4255-adbc-3b503cf8cb0f&via=rewards_link)**

### What you get

Using that link signs you up for the same Freebuff service everyone else gets.
What supporters get from Freebuff:

- access to its free AI coding environment, with no card or API key;
- AI-assisted software development in a real project workspace;
- desktop-based project workflows on Windows, macOS or Linux;
- AI agents for coding, testing and debugging, including parallel agents;
- the ability to explore Freebuff's own referral programme from inside the
  product once you have an account;
- Freebuff Cloud (browser workspace), the CLI and the mobile apps.

This page does not promise extra credits, free sessions, Freebucks, a signup
bonus or any other special reward. Any benefit you receive from Freebuff is the
benefit available to ordinary Freebuff users; the link only tells Freebuff who
referred you. Freebuff's current terms govern what a referral actually provides.

### How the referral supports development

When someone joins through this link and then satisfies Freebuff's referral
eligibility and activation requirements, the referring developer may receive
additional rewards under Freebuff's referral programme. Depending on the account
and the programme's current rules, those rewards can take the form of additional
sessions or usage allowances.

Eligibility is decided by Freebuff, not by PyroBuilds-cyber or this fork. At
the time of writing
the rules require the new account to sign up with a GitHub account at least four
months old and to actually use the service — creating an account alone is not
enough — and reward amounts, eligibility and limits can change. No fixed reward,
amount or approval is promised here. Check Freebuff's current terms and the
referral details shown in the product before relying on any reward.

This is **indirect support**: it is capacity to do development work in the
fork, not money paid to PyroBuilds-cyber or upstream AI10M. It is not a
donation, and no cash is transferred to PyroBuilds-cyber, Artem Yarulin or the
upstream project.

## Qoder

[Qoder](https://qoder.com/) is an agentic coding platform: instead of stopping at
a suggestion or a chat reply, it is built around an end-to-end loop that
understands a task and its context, plans the work, uses tools to execute it,
verifies the result and iterates toward the requested outcome. Qoder describes
itself as a family of agentic products rather than a single application.

### The surfaces are not the same product

Qoder's own documentation distinguishes these, and their capabilities differ.
Check the documentation for the surface you install:

| Surface | What it is | Notes |
| --- | --- | --- |
| **Qoder IDE** | A standalone editor for coding directly with agents | The standalone editor experience, including Experts Mode |
| **Qoder desktop app** | A separate agent workspace for delegating tasks | Qoder documents it as a different product from the IDE |
| **JetBrains plugin** | Qoder inside JetBrains IDEs | Capability set may differ from the standalone IDE |
| **CLI** | A terminal-based agent | For command-line and scripted workflows |
| **Cloud Agents / Agent SDK** | Managed execution and programmatic integration | For running agents off your machine or embedding them |
| **Mobile and web** | Companion access | Capabilities vary by surface |

### What the agent does

Across those surfaces, the documented capabilities relevant to real project work
are:

- **Project context and codebase understanding** through codebase indexing,
  Rules and persistent context; the paid plans add Repo Wiki, which generates and
  maintains structured documentation for a repository.
- **Planning multi-step work** before execution, with a plan you can review and
  adjust; Experts Mode adds a Lead Agent that decomposes the task and schedules
  specialist agents.
- **Searching and navigating project files**, locating code and mapping
  dependencies as part of a task.
- **Editing across multiple files**, including frontend and backend code in one
  task.
- **Running terminal commands** through the agent's terminal tool; whether a
  command needs confirmation depends on your permissions and execution settings.
- **Testing and verifying changes** — the QA role runs tests and builds and
  collects evidence, a code reviewer checks the result, and a debug role
  reproduces failures.
- **Iterating on feedback**: you can intervene during a run, adjust the plan or
  add requirements, and the agent continues from there.
- **Agent workflows and integrations**: single-agent Agent Mode, multi-agent
  Experts Mode, Custom Agents, Skills, Plugins, MCP servers, Hooks and commands.

### Plans

At the time of writing, Qoder lists a Free plan with limited completions and
next edits and bring-your-own-key support; eligible new users can receive a
one-time 2-week Pro trial that includes 300 Credits. Paid individual plans are
Lite at $10/month, Pro at $20/month, Pro+ at $60/month and Ultra at $200/month,
with monthly Credit allowances. Repo Wiki and Experts Mode are listed as
paid-plan features; the Pro trial includes them. Credit packs and
limited-time offers also exist. Prices, allowances and feature gating change —
check the official pricing page before subscribing.

Official links:

- Website: <https://qoder.com/>
- Documentation: <https://docs.qoder.com/>
- Pricing and plans: <https://docs.qoder.com/account/pricing>
- Downloads (IDE, JetBrains plugin, CLI): <https://qoder.com/download>

## Supporting development through Qoder

You can also support this work by joining Qoder through its referral campaign
link:

> **[Explore Qoder →](https://qoder.com/activities?referral_code=EkK0VZZRZz9fGSCzemIV2N20ii0RCeCA)**

Qoder runs this as a **limited-time Invite Friends campaign**, not a permanent
programme. It began on **29 October 2026**; Qoder lists the end date as **TBD**
and says it will be announced on the campaign page. The terms below were checked
against Qoder's official documentation on **2026-12-06**. They can change, and
Qoder states that it may adjust or terminate the campaign at any time. Always
read the current official terms before participating:
<https://docs.qoder.com/events/invite-friends>.

### What the invited user receives

Qoder advertises an ordinary new-user offer for eligible users: a 2-week Pro
trial with 300 Credits, once per user through one account, with eligibility
verified by Qoder.
That welcome offer is general, not a referral-specific bonus. In addition, the
campaign gives the invited user **500 Credits** if they make their **first paid
subscription** (individual Lite, Pro, Pro+ or Ultra) within 30 days of
registration. That 500-Credit reward is specific to the campaign; it is not a
signup bonus, and registering alone does not trigger it.

### What the referrer may receive

The referrer may receive Credits if the invited user completes the campaign
tasks. These are usage Credits for Qoder, not cash:

| Task | What the invited user must do | Referrer reward | Invited user reward |
| --- | --- | --- | --- |
| Registration | Start at least one task or conversation within 7 days of registering | 50 Credits | — |
| Activity | Start at least one task or conversation on 3 days within 7 days of registering | 100 Credits | — |
| First purchase | Make a first paid subscription to an individual Lite/Pro/Pro+/Ultra plan within 30 days of registering (add-on credit packs excluded) | 1,000 Credits | 500 Credits |

- A single invited user who completes all three tasks yields the referrer up to
  **1,150 Credits**; the invited user receives 500 Credits for the purchase.
- Rewards are paid out on the 8th day after registration (registration and
  activity) and the 14th day after the first purchase, and are valid for 30 days
  after they arrive.
- Each referrer can have at most **50 new users** counted in the campaign. The
  limit is shared across all three tasks and is consumed by registration, even
  if the invited user never completes a later task.
- Eligibility: referrers must be registered Qoder users; invited users must
  never have registered for Qoder, can be linked to only one referrer, and the
  relationship cannot be added after registration. Campaign benefits are
  non-transferable and cannot be redeemed for cash, and Qoder states that
  benefits obtained through abnormal means — such as virtualized environments,
  altered network settings or falsified device information — are not eligible.
  Qoder also states that only users using real devices normally are eligible.

### What this is and is not

This is an indirect way to support the fork's work: if a referral qualifies,
PyroBuilds-cyber (the fork owner) may receive Qoder Credits that can be used for
further development. It is **not** a donation, no money is transferred, and no
reward is guaranteed — a registration alone earns nothing, and the campaign may
end or change. Qoder is not funding upstream AI10M or the fork and has no
involvement in either.

## How referral support helps more than one project

The development capacity that referral rewards may provide is not limited to
AI10M. Additional capacity helps with work across the other projects we maintain
or contribute to:

- knowledge and technical experience collected during development carries over
  to other codebases;
- research, debugging experience, architectural insight and reusable engineering
  knowledge can be applied wherever they are relevant;
- better development workflows make it easier to maintain, test and improve
  several projects rather than one;
- AI10M is one example of the open-source work that can benefit from this wider
  effort.

Neither Freebuff nor Qoder funds these repositories directly, and referral
rewards are not automatically distributed between projects. The accurate
description is that rewards may provide additional development capacity, while
the knowledge gained through that work can contribute to improvements across
relevant projects.

## PayPal donations

If you would rather contribute directly than use a referral link, the
PyroBuilds-cyber fork accepts voluntary PayPal donations for its Windows-support
work. The QR code below is the fork's donation code, not an upstream AI10M
donation channel; Artem Yarulin does not receive these donations.

![PayPal donation QR code for AI10M](paypal/qr_code/donation_qr.webp)

Scanning the code with the PayPal mobile app is intended to open the donation
option for the fork's Windows-support work, where you can choose an amount.
Donations are **entirely voluntary**. They help cover the fork's ongoing
development, testing on additional hardware and Windows builds, maintenance and
the infrastructure used for builds and experiments. Nothing about the fork's
Windows work depends on them: the code and documentation remain public either
way.

The image is stored in the repository at
[`paypal/qr_code/donation_qr.webp`](paypal/qr_code/donation_qr.webp) and is
committed as supplied.

No tax-deductibility is claimed or implied, and this donation route is not
presented as a charity.

### If you cannot scan the code

The image is the canonical donation path for the fork. Decoded, it contains a
PayPal-managed link on `paypal.com` (`qrcodes/managed/61dbe85f-a49f-4401-93c0-4e45a68ca2c9`)
that is meant for the PayPal app; in a browser it currently redirects to
PayPal's mobile-app page rather than a checkout form. Because no browser-visitable
donation page has been verified, it is not published here as a clickable link.
Use the QR code with the PayPal app.

The payload has been decoded and checked in software; the app handoff itself has
not been tested on a physical device.

If the code cannot be scanned and you have no PayPal app, report it in the
repository where you obtained it (an issue where the tracker is enabled,
otherwise a pull request description); a verified browser-openable alternative
will be added only once one actually exists.

## More Open-Source Projects

AI10M is one project within a wider, evolving open-source development effort.
These are the repositories involved today:

- **AI10M** —
  <https://github.com/artemyarulin/AI10M>.
  The Windows-native support work documented in this contribution: three small
  Rust backends that bring the upstream dense-context, scheduling and webserver
  ideas to native Windows APIs, with tests and stated limits.
- **Obscura Improved** —
  <https://github.com/PyroBuilds-cyber/obscura.improved>. A fork of the Obscura
  headless browser engine, written in Rust for web scraping and AI-agent
  automation: real JavaScript through V8, Chrome DevTools Protocol support, and
  a drop-in replacement for headless Chrome with Puppeteer and Playwright. It is
  Apache-2.0 licensed, and its upstream is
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

Both platforms are simply examples of tools you can use to explore AI-assisted
and agentic development:

- Freebuff is a free way to try AI-assisted development on your own projects,
  with agents for building, testing and debugging. See
  [Freebuff Desktop](#freebuff-desktop).
- Qoder is an agentic coding platform for delegating multi-step development
  work, with planning, parallel specialists and verification. See
  [Qoder](#qoder).

You can also help AI10M specifically by:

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
exists for that. Using Freebuff, using Qoder and making a donation are all
optional; none is a requirement for using, building or contributing to any of
these projects.

## Independence and attribution

Freebuff and Qoder are separate, independent products. They are not the same
product, neither owns or operates the other, and neither sponsors, endorses or
maintains AI10M. Each referral link is an ordinary referral arrangement offered
by that platform, and both are optional.

AI10M is part of a broader open-source effort, but the projects do not all share
the same ownership, maintainers or funding arrangements. In particular:

- upstream AI10M was created and is maintained by **Artem Yarulin**; this fork
  does not claim authorship of that work;
- **PyroBuilds-cyber** owns and directs this fork and the Windows support work;
- the Freebuff and Qoder referral links and the PayPal QR support the
  PyroBuilds-cyber fork's Windows work only; Artem Yarulin and upstream AI10M do
  not receive those benefits and have not endorsed them;
- commit execution, model assistance and independent agentic tooling are
  attributed separately, as recorded in [`CREDITS.md`](CREDITS.md);
- Obscura Improved is a separate fork with its own upstream and history.

The full attribution boundaries and the verifiable Git evidence behind them are
in [`CREDITS.md`](CREDITS.md) and [`PROVENANCE.md`](PROVENANCE.md).
