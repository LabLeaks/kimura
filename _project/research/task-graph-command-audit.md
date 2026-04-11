# Task Graph Command Audit

## Purpose

This audit reviews the task command family against the now-explicit dependency model:
- parent/child links are dependency links
- a parent cannot close while descendants remain open
- descendants roll up into the parent before the parent rolls up further

The goal is to identify which parts of the current task command surface already honor that model and which parts still need policy decisions or fixes.

## Commands Reviewed

- `task create`
- `task start`
- `task status`
- `task show`
- `task cancel`
- `task close`

## Current State

### `task create`

Current behavior:
- if an active task exists, it becomes the default `parent_task`
- `--parent` overrides
- `--no-parent` forces a root task

Assessment:
- this is aligned with the task graph model
- the inferred-parent behavior is already a useful task-first wrapper

Remaining gap:
- no stronger graph validation exists yet beyond storing `parent_task`
- if more invariants are needed later, they should be added explicitly rather than implied

### `task start`

Current behavior:
- task start is task-first about workspace home selection
- it does not yet do anything special with the task graph beyond starting the selected task

Assessment:
- acceptable for now
- graph semantics here are weaker than lifecycle semantics, so this is not the current pressure point

### `task status` / `task show`

Current behavior:
- both surfaces show parent/dependency fields when present
- neither surface yet reports descendant state, rollup readiness, or graph-health summaries

Assessment:
- minimally acceptable
- likely insufficient once rollup becomes first-class

Remaining gap:
- the user cannot yet easily see whether a parent is blocked on open descendants without manually inspecting child tasks

### `task close`

Current behavior:
- now refuses closure while descendant tasks remain open
- current implementation walks descendant links recursively through `parent_task`

Assessment:
- this is now aligned with the updated spec
- this was the first concrete lifecycle mismatch and is now fixed

### `task cancel`

Current behavior:
- cancel currently deletes or archives the selected task based on task history and flags
- it clears runtime/workspace bindings for the selected task
- it does not yet have explicit policy for descendants

Assessment:
- this is the biggest remaining task-graph ambiguity in the current command family

Open question:
- should cancel refuse when open descendants exist, cascade, detach descendants, or archive the whole subtree?

Current recommendation:
- do not guess
- settle cancel semantics explicitly in the spec before changing implementation

## Bottom Line

This command family is partially aligned with the dependency model.

What is already in good enough shape:
- `task create` parent inference
- `task start` task-first home behavior
- `task close` descendant-close enforcement

What still needs explicit follow-on work:
- descendant visibility in `task status` / `task show`
- descendant-aware `task cancel` policy

## Recommended Next Work

1. Keep `task close` descendant enforcement covered in the Rust harness.
2. Decide `task cancel` semantics for tasks with descendants before changing that behavior.
3. After rollup is implemented, revisit `task status` / `task show` so they surface graph/rollup readiness more directly.
