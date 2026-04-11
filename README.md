# tjj

`tjj` is a task-first workflow engine on top of `jj`.

Canonical living project truth lives in:
- [`_project/PRODUCT.md`](_project/PRODUCT.md)
- [`_project/SPEC.md`](_project/SPEC.md)
- [`_project/BACKLOG.md`](_project/BACKLOG.md)

This repository is the source of truth for `tjj`.

## Core Model

`tjj` treats the task as the primary execution object.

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

`tjj` does not own push, fetch, publish, or land.

## Acceptance Model

Tasks may declare:
- checks
- reviews
- both
- neither

The command split is:
- `tjj task check`: run required checks without accepting
- `tjj task review`: render the canonical review packet for a specific review item
- `tjj task signoff`: privileged signing step for a review result
- `tjj task accept`: adjudication only; it may run checks and verify signoffs, but it never signs

The task contract is immutable after creation.
If the contract is wrong, create a new task and cancel the old one.

## Trust Boundary

Review signing is intentionally split:
- normal coding/execution agents may prepare review packets
- only the privileged signoff path should emit signed review artifacts
- signing secrets live in the per-user XDG `tjj` state root, not in repo-local files
- blocking ordinary coding/execution agents from that privileged path is an external agent-policy/sandbox concern, not something the local CLI can guarantee by itself

Repo-local durable review artifacts live under:
- `.tjj/reviews/`

Repo-local task state lives under:
- `.tjj/tasks/`
- `.tjj/tasks/archive/`
- `.tjj/rollups/`

Local runtime state lives under:
- `.tjj/workspaces/`
- `.tjj/runtime/`

## Current Direction

Current implementation work is focused on:
- keeping the product task-first while leaning harder on native `jj` primitives
- extending behavioral spec coverage as the implementation shifts
- hardening the check/review/signoff flow
- extending the first landed `rollup` slice and the remaining workspace-binding cleanup around it

## Supporting Docs

Supporting design/reference material lives under [`docs/`](docs/README.md).
