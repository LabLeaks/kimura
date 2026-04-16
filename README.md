# kimura

`kimura` is the product identity for this task-first workflow engine on top of `jj`.

`kimura` is the settled product identity for this repo.

Any remaining `tjj` references should be treated as legacy migration residue,
not as competing product naming.

Canonical shipped contract lives in:
- [`specs/`](specs/)

Private product framing, backlog, research, and planning follow the sibling
`projector` model: the private project source syncs across local/private working
copies, and only the needed agent-facing projection is expected to appear in the
published repo.

Current process direction:
- canonical product claims live under `specs/` in `special` format
- implemented behavior is inspected through `mise exec -- special spec`
- planned work is inspected through `mise exec -- special spec --all`
- groomed planned product work should live as `@planned` claims
- backlog work is the remaining underspecified gap between intended direction and honestly supported claims

This repository is the source of truth for shipped `kimura` code, contract, and
verification surfaces.

## Core Model

`kimura` treats the task as the primary execution object.

A task owns:
- immutable contract
- context refs and guidance
- acceptance contract
- current `jj` binding metadata
- durable local history

Inside a task, local execution is governed by:
- `do`
- `try`
- `done`

`jj` remains the substrate for:
- changes
- workspaces
- restore/status/diff
- recovery
- bookmark and remote workflows

`kimura` does not own push, fetch, publish, or land.

## Repo Config

Repo-wide human-authored `kimura` configuration lives at:
- `kimura.toml`

That file is for stable repo defaults and policy, such as:
- default work/review presets
- canonical context refs
- named task-environment policies
- reviewer defaults and artifact locations

Tool-owned mutable state stays under:
- `.kimura/`

## Linux Hardened Runtime Setup

On Linux hosts that restrict unprivileged user namespaces, hardened task
environments need a helper-capable `bubblewrap` copy.

Install the canonical helper path once as root:

```sh
sudo kimura runtime install-linux-bwrap-helper
```

That installs the helper at:
- `/usr/local/libexec/kimura/bwrap-helper`

After that, the Linux runtime auto-detects the helper path for hardened task
environments without requiring `KIMURA_TASK_ENVIRONMENT_RUNTIME_LINUX_BWRAP_BIN`.

## Acceptance Model

Tasks may declare:
- checks
- reviews
- both
- neither

The command split is currently implemented by the `kimura` CLI:
- `kimura task check`: run required checks, render review-item check packets, and attest them when privileged approval is available
- `kimura task accept`: close the task only when the current checked state and any required privileged approvals are satisfied

The task contract is immutable after creation.
If the contract is wrong, create a new task and cancel the old one.

## Trust Boundary

Privileged approval is intentionally split:
- normal coding/execution agents may run `task check` without approval access
- only a privileged approval path should attest required review items
- approval secrets live in the per-user XDG `kimura` state root, not in repo-local files
- blocking ordinary coding/execution agents from that privileged path is an external agent-policy or sandbox concern, not something the local CLI can guarantee by itself

Repo-local durable approval artifacts live under:
- `.kimura/reviews/`

Repo-local task state lives under:
- `.kimura/tasks/`
- `.kimura/tasks/archive/`
- `.kimura/rollups/`

Local runtime state lives under:
- `.kimura/workspaces/`
- `.kimura/runtime/`

## Current Direction

Current implementation work is focused on:
- keeping the product task-first while leaning harder on native `jj` primitives
- extending behavioral spec coverage as the implementation shifts
- hardening the check/approval/accept flow
- extending the first landed `rollup` slice and the remaining workspace-binding cleanup around it

## Install

Published binaries are intended to ship through GitHub Releases for `LabLeaks/kimura`.

Homebrew is the primary install path:

```sh
brew install LabLeaks/homebrew-tap/kimura
```

Cargo remains a secondary install path:

```sh
cargo install kimura
```

That installs the `kimura` binary.

## Release Automation

This repo now carries its own distribution and release automation contract in `special` format.

Run the Rust code review separately when you want it:

```sh
python3 scripts/review-rust-release-style.py
```

Before publishing, run that review locally and triage any findings. Then publish through the local wrapper so one process handles the manual checklist, `main` bookmark push, release tag push, GitHub release verification, and Homebrew formula update:

```sh
python3 scripts/tag-release.py 0.2.0
```

If the prerelease checklist is already complete, bypass the interactive prompts with:

```sh
python3 scripts/tag-release.py 0.2.0 --skip-checklist
```

For a no-side-effects dress rehearsal of the release targets, local tool availability, and planned publication commands:

```sh
python3 scripts/rehearse-release.py
```
