# tjj Architecture

This is supporting design/reference material.

Canonical living product truth lives in:
- [`../_project/PRODUCT.md`](../_project/PRODUCT.md)
- [`../_project/SPEC.md`](../_project/SPEC.md)

## System Split

`tjj` owns:
- repo config parsing
- task files and task graph
- local workflow semantics
- watcher enforcement
- check execution
- review packet construction
- signoff verification

`tjj-codex` owns:
- Codex-specific bootstrap/reminder behavior
- the privileged reviewer/signer execution path

## Product Boundary

Users should think in tasks, not raw `jj` workspaces.

`jj` owns substrate:
- change/workspace mechanics
- restore/status/diff
- operation-log recovery
- bookmarks and remote workflows

`tjj` owns workflow semantics:
- immutable task contracts
- acceptance contracts
- `do` / `try` / `done`
- watcher and lease policy
- review/signoff verification
- rollup semantics

## Task Model

A task is the durable execution object.

It owns:
- immutable contract
- context refs and guidance
- acceptance contract
- current `jj` binding metadata
- durable local history

Child tasks are dependency edges, not cosmetic grouping.
Children inherit parent context by default and must be accepted and rolled up before the parent is accepted.

## Acceptance Model

The acceptance contract may require:
- checks
- reviews
- both
- neither

Command split:
- `task check`: non-closing programmatic evaluation
- `task review`: canonical human/agent review packet
- `task signoff`: privileged signed review result
- `task accept`: adjudication only

## Storage Boundary

Versioned repo artifacts:
- `.tjj/tasks/`
- `.tjj/tasks/archive/`
- `.tjj/reviews/`

Repo-local runtime state:
- `.tjj/workspaces/`
- `.tjj/runtime/`

User-local sensitive state:
- XDG `tjj` state root
  - signoff secret
