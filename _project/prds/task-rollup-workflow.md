# PRD: Task Rollup Workflow

## Status

Accepted

## Why This Exists

`tjj` already has a clear execution model for starting, doing, trying, finishing, and closing task work.

What it does not yet have is a task-first integration primitive for:
- folding finished subtasks into their parent
- assembling a selected set of finished tasks into one clean local line
- preserving task provenance while keeping the local graph clean

Without that, users must drop to raw `jj` graph reasoning at exactly the point where `tjj` should still be helping them think in tasks.

## Existing Constraints

Already established:
- tasks are the primary `tjj` execution primitive
- `jj` owns graph-editing substrate
- bookmarks and all remote concerns remain outside `tjj`
- `task close` is acceptance/audit adjudication, not publication or landing

Subtask rule already implied by the product model:
- parent/child task links are dependency links
- a parent is not meaningfully done while its descendants remain open

## Locked Decisions

### 1. The primitive is named `rollup`

Decision:
- use `rollup`, not `merge`, as the product term

Reason:
- `merge` is overloaded with raw VCS semantics
- this workflow is task integration, not a promise of Git/JJ branch-merge behavior

### 2. `rollup` is local graph hygiene only

Decision:
- `rollup` is a local graph-preparation and integration primitive
- it has no remote, bookmark, publish, push, fetch, or land side effects

Implication:
- `rollup` stays inside the `tjj` boundary
- native `jj`/Git still own publication and remote interaction

### 3. `rollup` is distinct from `publish`

Decision:
- `publish` remains separately parked
- if a future publish helper ever exists, it must come after rollup and remain distinct from it

Implication:
- do not conflate “prepare one clean local line” with “share that line remotely”

### 4. Only finished work is eligible

Decision:
- only closed tasks may be rolled up

Implication:
- rollup is integration of adjudicated work, not a substitute for task completion discipline

### 5. Rolled-up tasks are archived, not deleted

Decision:
- after successful rollup, constituent tasks are archived rather than erased

Implication:
- task identity and history remain durable
- rollup must preserve provenance for which tasks were incorporated

### 6. Subtask rollup is fractal

Decision:
- descendants roll up into their parent before the parent rolls up into a larger unit

Implication:
- parent close depends on descendant closure
- parent integration depends on descendant rollup
- the same conceptual workflow applies at multiple levels of the task tree

### 7. `rollup` should stay thin over native `jj`

Decision:
- implement rollup using native `jj` graph operations wherever they already provide the needed substrate

Implication:
- prefer `jj` graph-editing primitives over new parallel task-VCS machinery
- only add `tjj`-native state where provenance or task-level workflow semantics truly require it

## Product Contract

The resulting contract is:

- `tjj rollup <task-id>...` is the task-first local integration primitive
- rollup operates on closed tasks only
- rollup produces one clean local integrated line on a chosen base
- rolled-up tasks are archived, not deleted
- provenance for included tasks is preserved
- rollup has no remote or bookmark side effects
- subtask rollup must happen before higher-level parent rollup

## Non-Goals

This slice should not:
- replace native `jj` graph editing
- become a remote publication surface
- become a bookmark-management surface
- hide push/fetch/remote side effects
- erase source-task identity after integration

## Open Design Details

Still to define before implementation:
- exact CLI shape beyond the base form `tjj rollup <task-id>...`
- default base selection and override flag shape
- how provenance is recorded with the smallest durable state that still satisfies the spec
- whether rollup artifacts need an explicit first-class record or can mostly rely on native `jj` history plus task archive metadata

## Recommended Next Work

1. Add explicit rollup language to `_project/SPEC.md`.
2. Prioritize a native-`jj` rollup substrate audit before implementation.
3. Define the minimal durable provenance record needed for rolled-up tasks.
4. Build spec-level tests around parent/subtask closure and rollup invariants before implementation hardens.
