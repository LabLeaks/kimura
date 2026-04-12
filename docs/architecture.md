# kimura Architecture

This is supporting design/reference material.

It is not the canonical product contract.

Canonical product behavior lives in:
- [`../specs/`](../specs/)

If anything here disagrees with `specs/`, `specs/` wins.

## System Split

`kimura` owns:
- repo config parsing
- task files and task graph
- local workflow semantics
- watcher enforcement
- check execution
- review packet construction
- signoff verification

`kimura-codex` owns:
- Codex-specific bootstrap/reminder behavior
- the privileged reviewer/signer execution path

## Product Boundary

Users should think in tasks, not raw `jj` workspaces.

`jj` owns substrate:
- change/workspace mechanics
- restore/status/diff
- operation-log recovery
- bookmarks and remote workflows

`kimura` owns workflow semantics:
- immutable task contracts
- acceptance contracts
- `do` / `try` / `done`
- watcher and task-workspace capability policy
- review/signoff verification
- rollup semantics
- distributed clone provenance on task files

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

Exact task fork/copy is the preferred product primitive for:
- lost-key recovery
- parallel solutioning

Fork/copy preserves the immutable task contract exactly.
If task metadata needs to change, create a new task derived from the old one instead.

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
- `.kimura/tasks/`
- `.kimura/tasks/archive/`
- `.kimura/reviews/`

Repo-local runtime state:
- `.kimura/workspaces/`
- `.kimura/runtime/`

User-local sensitive state:
- XDG `kimura` state root
  - task-workspace session credentials or verifier material
  - signoff secret

Harness policy:
- `.kimura/` protection for ordinary agents belongs in native harness/plugin sandboxing, not in a second ad hoc `kimura` sandbox
