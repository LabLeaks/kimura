/**
@area KIMURA.TESTS
Verifies the product contract and architecture seams through integration tests that exercise the real CLI and substrate rather than mocked workflow code.
*/
/**
@module KIMURA.TESTS.ACCEPTANCE
Integration tests that verify task check, approval, accept, and the closely related task-view surfaces those flows expose at the user-facing CLI.
*/
// @fileimplements KIMURA.TESTS.ACCEPTANCE
mod common;

use common::*;

// @verifies LIFECYCLE.TASK_ACCEPT.NO_CONTRACT_ACCEPTS_WITH_NOTE
#[test]
fn task_accept_with_no_contract_accepts_task_and_records_note() {
    let repo_root = unique_temp_dir("accept-no-contract");
    init_started_task(&repo_root, "1");

    let output = run_ok(&repo_root, &["task", "accept", "1", "--note", "ship it"]);
    assert!(output.contains("Task accept result: 1"));
    assert!(output.contains("Accepted: yes"));
    assert!(output.contains("Accept note: ship it"));
    assert!(output.contains("Checks:"));
    assert!(output.contains("- none"));

    let task = task_file(&repo_root, "1");
    assert_eq!(task_status(&repo_root, "1"), "accepted");
    assert_eq!(
        task["closeout"]["notes"].as_str().unwrap_or_default(),
        "ship it"
    );
    assert!(!task["closeout"]["accepted_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
}

// @verifies LIFECYCLE.TASK_ACCEPT.ACCEPTED_TASKS_REJECT_NEW_LOCAL_EXECUTION
#[test]
fn accepted_tasks_reject_new_do_and_try_execution() {
    let repo_root = unique_temp_dir("accepted-task-local-lockout");
    init_started_task(&repo_root, "1");

    let accepted = run_ok(&repo_root, &["task", "accept", "1"]);
    assert!(accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "1"), "accepted");

    let do_output = run_err_in_active_workspace(&repo_root, &["do", "post-accept"]);
    assert!(do_output.contains("task 1 is accepted and cannot run local execution"));

    let try_output = run_err_in_active_workspace(&repo_root, &["try", "post-accept"]);
    assert!(try_output.contains("task 1 is accepted and cannot run local execution"));
}

// @verifies LIFECYCLE.TASK_ACCEPT.REJECTS_ACCEPT_WHILE_LOCAL_EXECUTION_ACTIVE
#[test]
fn task_accept_rejects_active_local_execution() {
    let repo_root = unique_temp_dir("accept-rejects-active-do");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "active", "execution"]);

    let do_output = run_err(&repo_root, &["task", "accept", "1"]);
    assert!(do_output.contains(
        "task 1 has active local execution in workspace task-1; close the current do/try before accepting"
    ));
    assert_ne!(task_status(&repo_root, "1"), "accepted");

    let try_repo_root = unique_temp_dir("accept-rejects-active-try");
    init_started_task(&try_repo_root, "1");
    run_ok_in_active_workspace(&try_repo_root, &["try", "active", "review"]);

    let try_output = run_err(&try_repo_root, &["task", "accept", "1"]);
    assert!(try_output.contains(
        "task 1 has active local execution in workspace task-1; close the current do/try before accepting"
    ));
    assert_ne!(task_status(&try_repo_root, "1"), "accepted");
}

// @verifies LIFECYCLE.TASK_ACCEPT.ACCEPTED_TASKS_REJECT_STALE_LOCAL_EXECUTION_CONTINUATION
#[test]
fn accepted_tasks_reject_stale_done_and_undo_from_open_local_execution() {
    let done_repo_root = unique_temp_dir("accepted-rejects-stale-done");
    init_started_task(&done_repo_root, "1");
    run_ok_in_active_workspace(&done_repo_root, &["do", "stale", "done"]);
    mark_task_accepted(&done_repo_root, "1");

    let done_output = run_err_in_active_workspace(&done_repo_root, &["done"]);
    assert!(done_output.contains("task 1 is accepted and cannot run local execution"));

    let undo_repo_root = unique_temp_dir("accepted-rejects-stale-undo");
    init_started_task(&undo_repo_root, "1");
    run_ok_in_active_workspace(&undo_repo_root, &["do", "stale", "undo"]);
    mark_task_accepted(&undo_repo_root, "1");

    let undo_output = run_err_in_active_workspace(&undo_repo_root, &["undo"]);
    assert!(undo_output.contains("task 1 is accepted and cannot run local execution"));
}

// @verifies LIFECYCLE.TASK_ACCEPT.DESCENDANTS_MUST_ROLL_UP_BEFORE_PARENT_ACCEPTS
#[test]
fn task_accept_requires_descendants_to_be_rolled_up_first() {
    let repo_root = unique_temp_dir("accept-live-descendants");
    init_started_task(&repo_root, "1");

    let child_output = run_ok_in_active_workspace(&repo_root, &["task", "create", "child"]);
    assert!(child_output.contains("Created task 2: child"));
    run_ok(&repo_root, &["task", "start", "2"]);

    let grandchild_output =
        run_ok_in_active_workspace(&repo_root, &["task", "create", "grandchild"]);
    assert!(grandchild_output.contains("Created task 3: grandchild"));
    run_ok(&repo_root, &["task", "start", "3"]);
    run_ok_in_active_workspace(&repo_root, &["do", "grandchild", "work"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);

    let parent_blocked = run_err(&repo_root, &["task", "accept", "1"]);
    assert!(parent_blocked.contains("Task 1 still has live descendant tasks: 2, 3"));

    let child_blocked = run_err(&repo_root, &["task", "accept", "2"]);
    assert!(child_blocked.contains("Task 2 still has live descendant tasks: 3"));

    let grandchild_accepted = run_ok(&repo_root, &["task", "accept", "3"]);
    assert!(grandchild_accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "3"), "accepted");

    let child_still_blocked = run_err(&repo_root, &["task", "accept", "2"]);
    assert!(child_still_blocked.contains("Task 2 still has live descendant tasks: 3"));

    let rollup_grandchild = run_ok(&repo_root, &["rollup", "3"]);
    assert!(rollup_grandchild.contains("Included tasks: 3"));

    let child_accepted = run_ok(&repo_root, &["task", "accept", "2"]);
    assert!(child_accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "2"), "accepted");

    let parent_still_blocked = run_err(&repo_root, &["task", "accept", "1"]);
    assert!(parent_still_blocked.contains("Task 1 still has live descendant tasks: 2"));

    let rollup_child = run_ok(&repo_root, &["rollup", "2"]);
    assert!(rollup_child.contains("Included tasks: 2"));

    let parent_accepted = run_ok(&repo_root, &["task", "accept", "1"]);
    assert!(parent_accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "1"), "accepted");
}

// @verifies LIFECYCLE.TASK_CHECK.RUNS_WITHOUT_ACCEPTING
#[test]
fn task_check_runs_required_checks_and_marks_them_passed_without_accepting() {
    let repo_root = unique_temp_dir("task-check-pass");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("prog".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("check contract".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf check-ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_ok(&repo_root, &["task", "check", "1"]);
    assert!(output.contains("Task check result: 1"));
    assert!(output.contains("Ready to accept: yes"));
    assert!(output.contains("- passed: prog"));

    let task = task_file(&repo_root, "1");
    assert_ne!(task_status(&repo_root, "1"), "accepted");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "passed"
    );
}

// @verifies LIFECYCLE.TASK_CHECK.RUNS_WITHOUT_ACCEPTING
#[test]
fn task_check_reports_failed_checks_without_accepting() {
    let repo_root = unique_temp_dir("task-check-failed");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("failing check".to_string()),
                ),
                ("command".to_string(), Value::String("exit 7".to_string())),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_err(&repo_root, &["task", "check", "1"]);
    assert!(output.contains("Task check result: 1"));
    assert!(output.contains("Ready to accept: no"));
    assert!(output.contains("Checks:"));
    assert!(output.contains("- failed: check"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "failed"
    );
}

// @verifies LIFECYCLE.TASK_CHECK.RUNS_CHECK_COMMANDS_IN_TASK_WORKSPACE
#[test]
fn task_check_runs_commands_in_task_workspace_context() {
    let repo_root = unique_temp_dir("task-check-workspace-cwd");
    init_started_task(&repo_root, "1");
    std::fs::write(
        repo_root
            .join(".kimura-workspaces")
            .join("task-1")
            .join("PROBE.md"),
        "workspace-only",
    )
    .expect("workspace probe");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("workspace".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("workspace-scoped check".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String(
                        "test \"$(cat PROBE.md 2>/dev/null)\" = \"workspace-only\"".to_string(),
                    ),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_ok(&repo_root, &["task", "check", "1"]);
    assert!(output.contains("Task check result: 1"));
    assert!(output.contains("Ready to accept: yes"));
    assert!(output.contains("- passed: workspace"));
}

// @verifies LIFECYCLE.TASK_CHECK.RENDERS_FAILED_CHECK_REASONS
#[test]
fn task_check_treats_blank_commands_as_failed_with_reason() {
    let repo_root = unique_temp_dir("task-check-blank-command");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("blank".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("blank check".to_string()),
                ),
                ("command".to_string(), Value::String("   ".to_string())),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_err(&repo_root, &["task", "check", "1"]);
    assert!(output.contains("- failed: blank"));
    assert!(output.contains("reason: missing check command"));
}

// @verifies LIFECYCLE.TASK_ACCEPT.FAILED_ACCEPT_DOES_NOT_MUTATE_CLOSEOUT_NOTE
#[test]
fn failed_accept_does_not_overwrite_existing_closeout_note() {
    let repo_root = unique_temp_dir("failed-accept-keeps-closeout-note");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("needs check".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let mut task = task_file(&repo_root, "1");
    let closeout = ensure_table(&mut task, "closeout");
    closeout.insert("notes".to_string(), Value::String("keep-me".to_string()));
    write_task_file(&repo_root, "1", &task);

    let output = run_err(&repo_root, &["task", "accept", "1", "--note", "replace-me"]);
    assert!(output.contains("Accepted: no"));

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["closeout"]["notes"].as_str().unwrap_or_default(),
        "keep-me"
    );
}

// @verifies LIFECYCLE.TASK_VIEW.NO_ACTIVE_TASK_MESSAGE
#[test]
fn task_status_reports_no_active_jj_workspace_cleanly() {
    let repo_root = unique_temp_dir("task-status-no-active");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let default_output = run_ok(&repo_root, &["task", "status"]);
    assert_eq!(
        default_output.trim(),
        "No active kimura task for workspace: default"
    );

    run_ok(&repo_root, &["task", "create", "status", "task", "--root"]);
    run_ok(&repo_root, &["task", "start", "1"]);

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );

    let sibling_output = run_ok_in(&sibling, &["task", "status"]);
    assert_eq!(
        sibling_output.trim(),
        "No active kimura task for workspace: sibling"
    );

    run_ok(&repo_root, &["task", "pause", "1"]);
    let paused_elsewhere_output = run_ok_in(&sibling, &["task", "status"]);
    assert_eq!(
        paused_elsewhere_output.trim(),
        "No active kimura task for workspace: sibling"
    );
}

fn mark_task_accepted(repo_root: &std::path::Path, task_id: &str) {
    let mut task = task_file(repo_root, task_id);
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert("status".to_string(), Value::String("accepted".to_string()));
    let closeout = ensure_table(&mut task, "closeout");
    closeout.insert(
        "accepted_at".to_string(),
        Value::String("2026-04-16T00:00:00Z".to_string()),
    );
    write_task_file(repo_root, task_id, &task);
}

// @verifies LIFECYCLE.TASK_VIEW.LIVE_SUBTASKS_AND_ACCEPTANCE_SUMMARY
#[test]
fn task_status_and_show_use_acceptance_language_and_surface_live_subtasks() {
    let repo_root = unique_temp_dir("task-status-show-acceptance-language");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("status contract".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );
    let child_output = run_ok_in_active_workspace(&repo_root, &["task", "create", "child"]);
    assert!(child_output.contains("Created task 2: child"));

    let status_output = run_ok_in_active_workspace(&repo_root, &["task", "status"]);
    assert!(status_output.contains("Acceptance contract summary:"));
    assert!(status_output.contains("Open acceptance-contract items:"));
    assert!(status_output.contains("Live subtasks:"));
    assert!(status_output.contains("- 2 child (planned)"));

    let show_output = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(show_output.contains("Acceptance contract:"));
    assert!(
        show_output.contains("- [check] check: status contract command=printf ok status=pending")
    );
    assert!(show_output.contains("Live subtasks:"));
    assert!(show_output.contains("- 2 child (planned)"));
}

// @verifies LIFECYCLE.TASK_VIEW.ROLLED_UP_DESCENDANTS_RENDER_SEPARATELY
#[test]
fn task_status_and_show_surface_rolled_up_descendants_separately() {
    let repo_root = unique_temp_dir("task-view-rolled-up-descendants");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["task", "create", "child", "two"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    let task_two_home = managed_workspace_path(&repo_root, "2");
    run_ok_in(&task_two_home, &["do", "child", "two"]);
    run_ok_in(&task_two_home, &["done"]);
    run_ok(&repo_root, &["task", "accept", "2"]);

    run_ok_in(&task_one_home, &["task", "create", "child", "three"]);
    run_ok(&repo_root, &["task", "start", "3"]);
    let task_three_home = managed_workspace_path(&repo_root, "3");
    run_ok_in(&task_three_home, &["do", "child", "three"]);
    run_ok_in(&task_three_home, &["done"]);
    run_ok(&repo_root, &["task", "accept", "3"]);

    run_ok(&repo_root, &["rollup", "2", "3"]);

    let status_output = run_ok_in(&task_one_home, &["task", "status"]);
    assert!(status_output.contains("Live subtasks:"));
    assert!(status_output.contains("- (none)"));
    assert!(status_output.contains("Rolled-up descendants:"));
    assert!(status_output.contains("- 2 child two (rolled_up)"));
    assert!(status_output.contains("- 3 child three (rolled_up)"));

    let show_output = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(show_output.contains("Live subtasks:"));
    assert!(show_output.contains("- (none)"));
    assert!(show_output.contains("Rolled-up descendants:"));
    assert!(show_output.contains("- 2 child two (rolled_up)"));
    assert!(show_output.contains("- 3 child three (rolled_up)"));
}
