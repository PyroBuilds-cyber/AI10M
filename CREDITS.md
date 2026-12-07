# Credits and acknowledgements

This document records attribution for the AI10M fork maintained at
`PyroBuilds-cyber/AI10M` and for the work on the
`webscale-intelligence/windows-support` branch. It is kept separate from
[`README.md`](README.md), which remains identical to the upstream README.

> **Upstream copy:** this attribution accompanies the documentation-only
> contribution to `artemyarulin/AI10M`. It records the separate
> `PyroBuilds-cyber/AI10M` fork and its Windows branch. The Windows
> implementation is **not** part of this pull request.

## Project ownership and development

**PyroBuilds-cyber** is the project owner and holds responsibility for the
direction, review and release of this fork and its Windows support work: the
native Windows x86_64 backends, lifecycle hardening, tests, bounded soak
verification, documentation, and the `webscale-intelligence/windows-support`
branch. Commit authorship is recorded separately below.

The upstream project is
[`artemyarulin/AI10M`](https://github.com/artemyarulin/AI10M), created and
maintained by **Artem Yarulin** (`artemyarulin`). The fork's parent
relationship, Git author metadata and the unchanged root README preserve that
upstream authorship. The original AI10M research PoCs, source history, and
upstream documentation remain the work of their upstream authors; this fork
does not claim authorship of that upstream work.

## AI-assisted engineering

**DeepSeek V4.1 Flash** is the AI model used to assist the engineering,
development, and implementation workflow, including implementation support,
review, test design, and documentation. It provided AI-assisted development
capabilities; it did not independently develop or author the project, and it is
not the project owner.

PyroBuilds-cyber retains responsibility for the project's design decisions,
review, changes, and released code.

## Repository history and execution

Commit metadata records execution separately from ownership. Every non-merge
fork commit on this branch except the historical tag pass is authored by
**Buffy** with a Codebuff co-author line in the commit message; the historical
research/tag pass `985be9c` is authored by **WebScale Intelligence**. The only
merge commit in the fork-only history, `bd16494b99b96b36e7bf5156078ec79f4f222f9e`
from fork PR #1, is authored by **PyroLif Studio**; its tree is identical to
the documentation head `8e81ab5`. [`PROVENANCE.md`](PROVENANCE.md) records the
resulting branch head and commit counts. This section records who executed
those commits. It does not transfer project ownership, review responsibility or
upstream authorship, and it does not attribute the AI model to either
identity.

## Independent agentic tooling organisation

**MuroAXO** is an independent organisation/entity, separate from
PyroBuilds-cyber, the Codebuff team, and DeepSeek V4.1 Flash. It developed the
in-house agentic tooling used during the development workflow: workflow
infrastructure for coordinating tasks, context, and engineering work.

“In-house” here records that MuroAXO developed this tooling itself rather than
supplying a third-party agentic framework. It does not describe MuroAXO as a
department, subsidiary, internal product, or component of PyroBuilds-cyber or
the AI10M fork.

MuroAXO is credited for the agentic tooling only. It did not author the original
AI10M project and did not independently author the Windows implementation. The
AI model is credited separately to DeepSeek V4.1 Flash, and implementation work
is attributed separately to the Codebuff team in the repository history.

No claim is made here about MuroAXO's legal incorporation status, ownership, or
corporate structure.

## Supporting the project

[`SUPPORT.md`](SUPPORT.md) explains what the fork's Windows implementation
currently does, how to build and test it, how to report problems, and the
optional ways to support continued development: referral links for Freebuff
Desktop and Qoder, or a PayPal donation through the repository's QR code.

These are support arrangements, not attribution. They do not change the
ownership, authorship, review responsibility or upstream lineage recorded
above, and they do not make Freebuff or Qoder a sponsor, endorser or maintainer
of AI10M.

## Provenance

The repository-level provenance map is [`PROVENANCE.md`](PROVENANCE.md). It
links this attribution to exact commits, source tags and Agentic Brain records
without changing the upstream README. The map and this link were introduced
together in `7becac4`; later revisions update the map on the same branch, so the
reference resolves in the branch tree.
