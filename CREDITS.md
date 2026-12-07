# Credits and acknowledgements

This document records attribution for AI10M and for the Windows-native
contribution in this pull request, developed on the
`PyroBuilds-cyber/AI10M` fork's `webscale-intelligence/windows-support` branch.
It is kept separate from [`README.md`](README.md), which remains identical to
the upstream README.

## Project ownership and development

**PyroBuilds-cyber** maintains the PyroBuilds-cyber fork and holds
responsibility for the direction, review and release of its Windows support
work: the native Windows x86_64 backends, lifecycle hardening, tests, bounded
soak verification, documentation, and the
`webscale-intelligence/windows-support` branch. Commit authorship is recorded
separately below.

The upstream project is
[`artemyarulin/AI10M`](https://github.com/artemyarulin/AI10M), created and
maintained by **Artem Yarulin** (`artemyarulin`). The fork's parent
relationship, Git author metadata and the unchanged root README preserve that
upstream authorship. The original AI10M research PoCs, source history, and
upstream documentation remain the work of their upstream authors; this fork
does not claim authorship of that upstream work.

## AI-assisted engineering

The project states that **DeepSeek V4.1 Flash** was the AI model used to assist
the engineering, development, and implementation workflow, including
implementation support, review, test design, and documentation. It provided
AI-assisted development capabilities; it did not independently develop or author
the project, and it is not the project owner. This model attribution is
project-stated; repository metadata and the Agentic Brain records do not
independently name the model.

PyroBuilds-cyber retains responsibility for the Windows contribution's design
decisions, review, changes, and released code.

## Repository history and execution

Commit metadata records execution separately from ownership. Every non-merge
fork commit on the source branch except the historical tag pass is authored by
**Buffy** with a Codebuff co-author line in the commit message; the historical
research/tag pass `985be9c` is authored by **WebScale Intelligence**. The source
branch merge commit `bd16494` is authored by **PyroLif Studio**. This section
records who executed those commits. It does not transfer project ownership, review
responsibility or upstream authorship, and it does not attribute the AI model
to either identity.

## Independent agentic tooling organisation

The project states that **MuroAXO** is an independent organisation/entity,
separate from PyroBuilds-cyber, the Codebuff team, and DeepSeek V4.1 Flash. It
developed the in-house agentic tooling used during the development workflow:
workflow infrastructure for coordinating tasks, context, and engineering work.

“In-house” here records that MuroAXO developed this tooling itself rather than
supplying a third-party agentic framework. It does not describe MuroAXO as a
department, subsidiary, internal product, or component of PyroBuilds-cyber or
the AI10M fork.

MuroAXO is credited for the agentic tooling only. It did not author the original
AI10M project and did not independently author the Windows implementation. The
AI model is credited separately to DeepSeek V4.1 Flash, and implementation work
is attributed separately to the Codebuff team in the repository history.

This organisational and tooling attribution is project-stated. No claim is made
here about MuroAXO's legal incorporation status, ownership, or corporate
structure, and the repository does not independently verify its tooling mapping.

## Supporting the fork's Windows work

[`SUPPORT.md`](SUPPORT.md) explains what this Windows implementation currently
does, how to build and test it, how to report problems, and the optional ways to
support the PyroBuilds-cyber fork's Windows work: referral links for Freebuff
Desktop and Qoder, or a PayPal donation through the fork's QR code.

These routes support the fork, not Artem Yarulin or upstream AI10M. They are not
endorsed by Artem or upstream, and they do not change the ownership, authorship,
review responsibility or upstream lineage recorded above. They also do not make
Freebuff or Qoder a sponsor, endorser or maintainer of AI10M.

## Provenance

The repository-level provenance map is [`PROVENANCE.md`](PROVENANCE.md). It
links this attribution to exact commits, source tags and Agentic Brain records
without changing the upstream README. The map and this link were introduced
together in `7becac4`; later revisions update the map on the same branch, so the
reference resolves in the branch tree.
