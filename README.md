# kimura

`kimura` is the product identity for this task-first workflow engine on top of `jj`.

`kimura` is the settled product identity for this repo.

Any remaining `tjj` references should be treated as legacy migration residue,
not as competing product naming.

Canonical living project truth lives in:
- [`specs/`](specs/)
- [`_project/PRODUCT.md`](_project/PRODUCT.md) for framing and principles
- [`_project/BACKLOG.md`](_project/BACKLOG.md) for underspecified queueing

Current process direction:
- canonical product claims live under `specs/` in `special` format
- implemented behavior is inspected through `mise exec -- special spec`
- planned work is inspected through `mise exec -- special spec --all`
- groomed planned product work should live as `@planned` claims
- backlog work is the remaining underspecified gap between intended direction and honestly supported claims

This repository is the source of truth for `kimura`.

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

## Acceptance Model

Tasks may declare:
- checks
- reviews
- both
- neither

The command split is currently implemented by the `kimura` CLI:
- `kimura task check`: run required checks without accepting
- `kimura task review`: render the canonical review packet for a specific review item
- `kimura task signoff`: privileged signing step for a review result
- `kimura task accept`: adjudication only; it may run checks and verify signoffs, but it never signs

The task contract is immutable after creation.
If the contract is wrong, create a new task and cancel the old one.

## Trust Boundary

Review signing is intentionally split:
- normal coding/execution agents may prepare review packets
- only the privileged signoff path should emit signed review artifacts
- signing secrets live in the per-user XDG `kimura` state root, not in repo-local files
- blocking ordinary coding/execution agents from that privileged path is an external agent-policy/sandbox concern, not something the local CLI can guarantee by itself

Repo-local durable review artifacts live under:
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
- hardening the check/review/signoff flow
- extending the first landed `rollup` slice and the remaining workspace-binding cleanup around it

## Supporting Docs

Supporting design/reference material lives under [`docs/`](docs/AGENTS.md).
