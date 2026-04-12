# Task Cancel Command Audit

This audit reviews `kimura task cancel` against the current task-graph and immutability contract:
- cancel is the universal abandon/remove verb
- cancel cascades through descendants recursively
- draft/no-history tasks delete by default
- started/history-bearing tasks archive by default
- `--no-archive` is the explicit destructive override
- if any descendant has execution history, the canceled parent must archive too

## Current Surface

Current command shape:
- `kimura task cancel <task-id> [--no-archive]`

Current implementation does:
- choose delete vs archive based on task history and the explicit override
- recurse through descendants with the same regular delete/archive behavior
- clear active workspace/runtime bindings for affected tasks
- preserve task-id monotonicity by never reusing ids
- render a typed cancel result rather than assembling output inline

## Current Assessment

Spec adherence is now directly covered:
- draft delete behavior is covered
- history-bearing archive behavior is covered
- `--no-archive` destructive override is covered
- recursive descendant cascade is covered
- parent archival on descendant history is now covered directly

Stringiness is low here:
- command parsing is typed through `clap`
- delete/archive policy is runtime logic, not status-string branching in the command layer
- result rendering is centralized

## Direct Rust Coverage

The split integration suite now covers:
- `task_cancel_deletes_draft_tasks_without_history`
- `task_cancel_archives_history_bearing_tasks_and_clears_runtime_bindings`
- `task_cancel_no_archive_forces_delete_even_with_history`
- `task_cancel_cascades_regular_behavior_through_descendants`
- `task_cancel_archives_parent_when_descendant_has_history`

## Remaining Gaps

- none in the core cancel contract
- future work here is likely UX polish or richer reporting, not command-boundary confusion

## Bottom Line

`task cancel` is now in good shape:
- the product rule is explicit
- the implementation matches it
- the important recursive/archive edge cases are directly covered
