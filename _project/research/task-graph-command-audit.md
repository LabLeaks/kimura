# Task Graph Command Audit

## Purpose

This audit reviews the task command family against the now-explicit dependency model:
- parent/child links are dependency links
- a parent cannot be accepted while descendants remain live
- descendants must be accepted and rolled up into the parent before the parent rolls up further

The goal is to identify which parts of the current task command surface already honor that model and which parts still need policy decisions or fixes.

## Commands Reviewed

- `task create`
- `task start`
- `task status`
- `task show`
- `task cancel`
- `task accept`

## Current State

### `task create`

Current behavior:
- if an active task exists, it becomes the default `parent_task`
- `--parent` overrides
- `--no-parent` forces a root task

Assessment:
- this is aligned with the task graph model
- the inferred-parent behavior is already a useful task-first wrapper
- direct Rust coverage now exists for:
  - active-parent inference
  - `--no-parent`
  - explicit parent override
  - recursive inherited context
  - default-template then explicit-template overlay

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
- both now surface live subtasks
- both now surface rolled-up descendants separately from live subtasks

Assessment:
- aligned with the current task/rollup model
- good enough for the current slice

Remaining gap:
- there is still room for clearer rollup-readiness or graph-health summaries if those become necessary in practice

### `task accept`

Current behavior:
- now refuses acceptance while live descendant tasks remain
- current implementation walks descendant links recursively through `parent_task`

Assessment:
- this is now aligned with the updated spec
- this was the first concrete lifecycle mismatch and is now fixed

### `task cancel`

Current behavior:
- cancel currently deletes or archives the selected task based on task history and flags
- it clears runtime/workspace bindings for the selected task
- it now cascades through descendants using the same regular cancel/archive behavior recursively

Assessment:
- the product decision is now explicit: cancel should cascade through descendants using the same regular cancel/archive behavior recursively
- this is now aligned with the updated spec
- direct Rust coverage now also pins the edge case where a parent with no local history must still archive because a descendant has history

## Bottom Line

This command family is partially aligned with the dependency model.

What is already in good enough shape:
- `task create` parent inference
- `task create` default-template and explicit-template layering
- `task start` task-first home behavior
- `task accept` descendant-live enforcement
- `task cancel` recursive descendant handling
- `task status` / `task show` split live subtasks from rolled-up descendants

What still needs explicit follow-on work:
- none in the basic dependency contract
- future improvements here are now about richer summaries rather than missing core visibility

## Recommended Next Work

1. Keep `task accept` descendant enforcement covered in the Rust harness.
2. Keep recursive descendant-aware `task cancel` covered in the Rust harness.
3. If operator feedback warrants it, add explicit rollup-readiness summaries on top of the current live-vs-rolled-up descendant split.
