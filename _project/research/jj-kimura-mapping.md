# `jj` / `kimura` Mapping

This is supporting reference material.
Canonical living truth lives in:
- [`../PRODUCT.md`](../PRODUCT.md)
- [`../../specs/`](../../specs/)

This document defines the boundary across the full `kimura` surface.

The top-level rule is:

- `jj` owns version-control substrate
- `kimura` owns task/workflow semantics
- users think in `kimura` tasks, not raw `jj` objects

## Core rule

In `kimura` product terms, the execution primitive is the task.

An active task maps onto:
- one underlying `jj` workspace home
- one primary live `jj` change

But that does **not** make `workspace` or `change` co-equal user-facing `kimura` objects.

The intended UX is:
- users reason about tasks
- `kimura` manages underlying workspace/change mechanics
- raw `jj` identities are mostly substrate and debugging detail

## Full-surface mapping

### Repo bootstrap: `kimura init`

`jj` owns:
- repo creation/adoption
- colocated Git/JJ substrate

`kimura` owns:
- repo-local workflow scaffolding
- `.kimura.toml`
- task/template/review directories
- protection/review defaults

Rule:
- `kimura init` is a task/workflow bootstrap around native repo substrate
- it should not expose repo-adoption internals as the main user concept

### Task files and task graph

`jj` does not own:
- task ids
- title/description/planned work
- context refs/guidance
- acceptance
- parent/child task graph

`kimura` owns all of that durable workflow state.

Rule:
- task identity is a `kimura` primitive
- no raw `jj` object is a substitute for the task envelope

### Task start / active execution home

`jj` owns:
- workspaces
- working-copy changes

`kimura` owns:
- deciding which task is active
- mapping a task onto one underlying execution home
- emitting the execution brief/context at start

Rule:
- `task start <id>` should create or reuse the task's workspace/change home
- launching `task start` from a random underlying `jj` workspace should not redefine the task model
  around that workspace
- workspace relocation, if allowed at all, should be explicit task behavior, not incidental binding

### Task status / task show

`jj` owns:
- current working-copy state
- diff/status/change identity

`kimura` owns:
- task-centric presentation
- acceptance summary
- task-local history
- current task binding view
- rolled-up descendant provenance

Rule:
- status/show should surface `jj` facts through the task model
- they should not make raw workspace identity look like the primary user object

### Local change layer: `do` / `try` / `done`

`jj` owns:
- creating/editing changes
- duplicating/splitting/moving history
- restoring working state

`kimura` owns:
- local intent declarations
- retrieval-packet generation
- try-set semantics
- archived try ids/catalog
- durable do checkpoint history

Rule:
- `do` / `try` / `done` should be thin workflow wrappers on native `jj` change operations
- archived try identity remains `kimura` state even if archived try payload is a native `jj` change

### Task cancel

`jj` owns:
- abandoning or preserving underlying changes

`kimura` owns:
- task lifecycle semantics
- delete-vs-archive policy
- clearing task runtime bindings

Rule:
- `task cancel` is not just `jj abandon`
- it is task adjudication plus cleanup around the underlying change/workspace state

### Task accept / checks / reviews

`jj` owns:
- at most the current change/commit facts referenced by the acceptance flow

`kimura` owns:
- whether the task is acceptable
- check evaluation
- review/signoff verification
- review artifact contract

Rule:
- `task accept` is not a VCS operation
- it is a workflow adjudication step over task state and signed evidence

### Watcher / capability / rollback policy

`jj` owns:
- restore mechanics
- status/diff inspection used by enforcement

`kimura` owns:
- JJ-visible unauthorized-write policy
- task-workspace capability authorization
- watcher runtime
- restore-after-write enforcement semantics

Rule:
- `jj restore` is substrate
- deciding when unauthorized state must be restored is a `kimura` policy concern

### Templates

`jj` does not own task templates.

`kimura` owns:
- default task template inheritance
- explicit template overlays
- stdout/stderr contract for template commands

### Recovery

`jj` owns:
- operation log
- undo/redo
- operation restore/revert

`kimura` owns:
- operator guidance
- recovery-safe workflow policy

Rule:
- `kimura` should lean on `jj undo`, `jj op log`, and `jj op restore`
- it should not invent a second recovery system

### Publication / Git interop

`jj` owns:
- bookmarks
- Git push/fetch interoperability

Rule:
- bookmark identity is not task identity
- bookmarks are publication substrate, not the durable work record
- remote concerns stay in `jj`/Git, not `kimura`
- `kimura` should not wrap publish, fetch, push, remote selection, or land as first-class workflow commands

### Task rollup / local integration

`jj` owns:
- graph-editing substrate such as rebase/squash/new/abandon-class operations

`kimura` owns:
- task-set selection
- parent/descendant rollup rules
- provenance preservation for rolled-up tasks
- archive semantics for rolled-up source tasks

Rule:
- `rollup` is the local task-integration primitive
- `rollup` is not publish
- `rollup` should stay thin over native `jj` graph operations rather than inventing a parallel VCS layer

### Retrieval packets / local context injection

`jj` does not own:
- local intent packets
- seed file/symbol anchors
- nearby-doc/pattern/test retrieval policy

`kimura` owns all of that.

Rule:
- retrieval packets are workflow/context state, not VCS state

## Do Not Confuse These

- task != workspace
  A task maps to a workspace home, but users should reason about the task.
- task != change
  A task can outlive multiple underlying `jj` changes as work evolves.
- task != bookmark
  A bookmark is a publication pointer, not the durable work record.
- rollup != publish
  Local task integration and remote sharing are separate concerns.
- task history != `jj` operation log
  The operation log is repo recovery substrate, not task-local intent/history.
- archived try catalog != native branch list
  Archived tries are task-local workflow records that may point at native `jj` changes.
- `task accept` != commit / push / land
  Acceptance is a task adjudication step.
- watcher authorization != `jj` permissions
  `jj` provides restore/status substrate; `kimura` defines the enforcement policy.

## Product-language rule

When writing `kimura` docs:

- prefer `task` over `workspace`
- treat `workspace`, `change`, and `bookmark` as substrate unless the audience is explicitly
  operator/debugging oriented
- do not casually describe `task`, `workspace`, `change`, and `bookmark` as co-equal first-class
  user objects

## Current implementation gaps

The intended model is task-first.

Current implementation is not fully there yet:
- `.kimura/workspaces/` still carries more visible binding state than the target model likely wants
- the explicit workspace-path plus capability-enforcement task-workspace model is partially implemented but not fully closed
- signed session-credential replacement for the older lease model is implemented, but single-lease pause/resume/fork semantics are still follow-on work

Current implemented task-home behavior:
- if a task already has a home, `task start` reuses it
- if an unbound task is started from a non-home raw workspace, `task start` creates a dedicated
  task home instead of rebinding that workspace

Target product model:
- every task should have a dedicated managed home
- humans should normally land there immediately through shell integration after `task start`
- agents and subagents should normally run there by using that workspace as `cwd`
- exact task fork/copy should handle lost-key recovery and parallel solutioning without mutating the original task contract
