# Task Accept Command Audit

This audit reviews `kimura task accept` against the current acceptance contract:
- accept is adjudication, not a blind status flip
- it may run checks directly
- it must verify required review signoffs
- it must refuse acceptance while descendants remain live
- it must never sign on its own
- once accepted, the task must reject new `do` / `try` execution

## Current Surface

Current command shape:
- `kimura task accept <task-id> [--note <text>]`

Current implementation does:
- reject acceptance when live descendants still need rollup
- run checks directly
- verify review signoffs and surface missing reviews
- render review packets when required reviews are still pending
- persist acceptance-item status updates back to the task file
- record acceptance timestamp and optional note on success
- return nonzero when the task is still not accepted

## Current Assessment

Spec adherence is now directly covered:
- acceptance with no contract is covered
- descendant-live rejection is covered
- passed checks leading to acceptance are covered
- failed checks preventing acceptance are now covered directly
- missing review signoff preventing acceptance is covered
- stale or tampered signoff rejection is covered
- accepted-task local execution lockout is covered

Stringiness is low here:
- command parsing is typed
- accepted/not-accepted logic is runtime/domain logic
- result rendering is centralized and consistent across success and failure paths

## Direct Rust Coverage

The split integration suite now covers:
- `task_accept_with_no_contract_accepts_task_and_records_note`
- `task_accept_requires_descendants_to_be_rolled_up_first`
- `task_accept_runs_required_checks_and_marks_them_passed`
- `task_accept_reports_failed_checks_without_accepting`
- `task_accept_stays_pending_until_required_review_is_signed`
- `task_accept_rejects_tampered_review_signoff`
- `task_accept_rejects_stale_pass_signoff_after_task_state_changes`
- `task_accept_rejects_pass_signoff_after_review_contract_drift`
- `accepted_tasks_reject_new_do_and_try_execution`

## Remaining Gaps

- none in the core accept command contract
- future work here is likely review UX polish or richer packet presentation, not boundary confusion in the accept command itself

## Bottom Line

`task accept` is now in good shape:
- the spec contract is explicit
- the implementation matches it
- both happy-path and unhappy-path acceptance behavior are directly covered
