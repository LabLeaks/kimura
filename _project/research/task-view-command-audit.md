# Task View Command Audit

This audit reviews `kimura task status` and `kimura task show` against the current task-first visibility contract:
- `task status` reports the active task for the current workspace
- `task status` reports cleanly when no task is active
- both surfaces use acceptance language, not the old close language
- both surfaces show live subtasks separately from rolled-up descendants
- `task show` exposes the durable task record, including local history and archived-try visibility

## Current Surface

Current command shape:
- `kimura task status`
- `kimura task show <task-id>`

Current implementation does:
- render a dedicated no-active-workspace message for `task status`
- render active task identity, current JJ binding, and acceptance summary
- show open acceptance-contract items when present
- show live subtasks and rolled-up descendants as separate sections
- show local history and archived-try counts in both surfaces, with richer durable detail in `task show`

## Current Assessment

Spec adherence is directly covered:
- no-active-workspace `task status` output is covered
- acceptance-language rendering is covered
- live-subtask visibility is covered
- rolled-up descendant visibility is covered

Stringiness is low here:
- command handlers only fetch state and pass it to render helpers
- status accounting is driven by typed acceptance status enums
- output shape is centralized in `render/task.rs`

## Direct Rust Coverage

The split integration suite now covers:
- `task_status_reports_no_active_workspace_cleanly`
- `task_status_and_show_use_acceptance_language_and_surface_live_subtasks`
- `task_status_and_show_surface_rolled_up_descendants_separately`

## Remaining Gaps

- none in the core view contract
- future work here is likely richer graph-health summaries, not boundary confusion in the current command surfaces

## Bottom Line

`task status` and `task show` are now in good shape:
- the spec contract is explicit
- the implementation matches it
- the main visibility invariants are directly covered
