<!-- [TAG: DOC_README] -->
# AI10M

LLM solves all kind of possible programming problems, so only tasks that are left for human are impossible. 

Let's try to solve that one: How to run 10 million of Codex CLI on one machine with 100GB RAM?

- [Part 1](https://kapteko.com/running-10-million-codex-clis-on-one-server-lfi-processes/) tells about LFI, sandboxes and processes overhead in Linux. [poc/lfi-runtime-minimal](poc/lfi-runtime-minimal/) is Rust LFI runtime, a throw away PoC
- [Part 2](https://kapteko.com/userland_linux_scheduler_in_rust) tells about building custom userland schedule. Source available at [poc/scheduler-raw-threads](poc/scheduler-raw-threads/)
- [Part 3](https://kapteko.com/15_million_webservers/) explores extemely dense environments for running millions of webservers - userland network stack, smoltcp, DPDK, AF_XDP. Proof of concept is at [pod/ten-million-webservers](poc/ten-million-webservers/)

## Credits and acknowledgements

- **PyroBuilds-cyber — project owner and developer.** This fork is owned and
  maintained by PyroBuilds-cyber, the human developer responsible for the
  Windows-native implementation, its hardening, tests, documentation, and the
  `webscale-intelligence/windows-support` branch. The original AI10M research
  PoCs and upstream history remain the work of their upstream authors.

- **DeepSeek V4.1 Flash — AI-assisted engineering.** DeepSeek V4.1 Flash was
  used as an AI model within the engineering and development workflow,
  assisting with implementation work, review, testing, and documentation. It
  did not independently develop or author the project; the project owner
  remains responsible for the design decisions, changes, and released code.

- **MuroAXO — in-house agentic tooling.** The AI agentic tooling used for this
  work was developed in-house by MuroAXO rather than being supplied by an
  external agentic tooling framework. It supported the engineering workflow and
  is not a runtime dependency of the Windows implementation.

