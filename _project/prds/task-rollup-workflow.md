# PRD: Task Rollup Workflow

## Status

Accepted, first implementation slice landed

## Why This Exists

`tjj` already has a clear execution model for starting, doing, trying, finishing, and closing task work.

What it does not yet have is a task-first integration primitive for:
- folding finished subtasks into their parent
- assembling a selected set of finished tasks into one clean local line
- preserving task references/provenance while keeping the local graph clean

Without that, users must drop to raw `jj` graph reasoning at exactly the point where `tjj` should still be helping them think in tasks.

## Existing Constraints

Already established:
- tasks are the primary `tjj` execution primitive
- `jj` owns graph-editing substrate
- all remote concerns remain outside `tjj`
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
- rollup must preserve references/provenance for which tasks were incorporated

### 6. Rollup does not collapse tasks into a new task identity

Decision:
- rollup prepares an integrated line, but it does not replace the included tasks with a synthetic new task

Implication:
- the result must keep traceable references back to the contributing tasks
- task identity stays with the original tasks rather than moving into a new integration object

### 7. Subtask rollup is fractal

Decision:
- descendants roll up into their parent before the parent rolls up into a larger unit

Implication:
- parent close depends on descendant closure
- parent integration depends on descendant rollup
- the same conceptual workflow applies at multiple levels of the task tree

### 8. Default base is repo policy, not ad hoc caller state

Decision:
- the default rollup base comes from required repo-level config

Implication:
- rollup should be reproducible and repo-shaped rather than dependent on whatever raw `jj` state the caller happened to be in

### 9. `rollup` should stay thin over native `jj`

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
- the default base comes from required repo-level config
- if all selected tasks share a common parent, rollup targets that parent's live task change
- if not, rollup creates a dedicated local rollup workspace on the chosen base
- a closed parent task cannot accept descendant rollup
- rolled-up tasks are archived, not deleted
- references/provenance for included tasks are preserved
- rollup writes a durable repo-local provenance record under `.tjj/rollups/`
- rollup has no remote side effects
- rollup does not collapse multiple tasks into one new task identity
- subtask rollup must happen before higher-level parent rollup

## Non-Goals

This slice should not:
- replace native `jj` graph editing
- become a remote publication surface
- hide push/fetch/remote side effects
- erase source-task identity after integration

## Remaining Follow-On

Still to tighten after the first slice:
- how much rollup provenance should surface directly in `task show` / `task status`
- whether parent close should eventually require descendant rollup rather than only descendant closure
- whether later rollup UX needs explicit labels/notes in addition to task ids and base selection

## Recommended Next Work

1. Add explicit rollup language to `_project/SPEC.md`.
2. Prioritize a native-`jj` rollup substrate audit before implementation.
3. Define the minimal durable provenance record needed for rolled-up tasks.
4. Build spec-level tests around parent/subtask closure, cascade-cancel, child-context inheritance, and rollup invariants before implementation hardens.
