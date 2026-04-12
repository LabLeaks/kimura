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

    let do_output = run_err(&repo_root, &["do", "post-accept"]);
    assert!(do_output.contains("task 1 is accepted and cannot accept new local execution"));

    let try_output = run_err(&repo_root, &["try", "post-accept"]);
    assert!(try_output.contains("task 1 is accepted and cannot accept new local execution"));
}

// @verifies LIFECYCLE.TASK_ACCEPT.DESCENDANTS_MUST_ROLL_UP_BEFORE_PARENT_ACCEPTS
#[test]
fn task_accept_requires_descendants_to_be_rolled_up_first() {
    let repo_root = unique_temp_dir("accept-live-descendants");
    init_started_task(&repo_root, "1");

    let child_output = run_ok(&repo_root, &["task", "create", "child"]);
    assert!(child_output.contains("Created task 2: child"));
    run_ok(&repo_root, &["task", "start", "2"]);

    let grandchild_output = run_ok(&repo_root, &["task", "create", "grandchild"]);
    assert!(grandchild_output.contains("Created task 3: grandchild"));
    run_ok(&repo_root, &["task", "start", "3"]);
    run_ok(&repo_root, &["do", "grandchild", "work"]);
    run_ok(&repo_root, &["done"]);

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

// @verifies LIFECYCLE.TASK_ACCEPT.RUNS_REQUIRED_CHECKS
#[test]
fn task_accept_runs_required_checks_and_marks_them_passed() {
    let repo_root = unique_temp_dir("accept-check");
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

    let output = run_ok(&repo_root, &["task", "accept", "1"]);
    assert!(output.contains("Accepted: yes"));
    assert!(output.contains("- passed: prog"));

    let task = task_file(&repo_root, "1");
    assert_eq!(task_status(&repo_root, "1"), "accepted");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "passed"
    );
}

// @verifies LIFECYCLE.TASK_ACCEPT.FAILED_CHECKS_BLOCK_ACCEPTANCE
#[test]
fn task_accept_reports_failed_checks_without_accepting() {
    let repo_root = unique_temp_dir("accept-failed-check");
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

    let output = run_err(&repo_root, &["task", "accept", "1"]);
    assert!(output.contains("Task accept result: 1"));
    assert!(output.contains("Accepted: no"));
    assert!(output.contains("Checks:"));
    assert!(output.contains("- failed: check"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "failed"
    );
}

// @verifies LIFECYCLE.TASK_CHECK.RUNS_WITHOUT_ACCEPTING
#[test]
fn task_check_runs_checks_without_closing_task() {
    let repo_root = unique_temp_dir("task-check");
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
                    Value::String("smoke check".to_string()),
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
    assert!(output.contains("- passed: check"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");
}

// @verifies LIFECYCLE.TASK_VIEW.NO_ACTIVE_TASK_MESSAGE
#[test]
fn task_status_reports_no_active_workspace_cleanly() {
    let repo_root = unique_temp_dir("task-status-no-active");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let output = run_ok(&repo_root, &["task", "status"]);
    assert_eq!(
        output.trim(),
        "No active kimura task for workspace: default"
    );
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
    let child_output = run_ok(&repo_root, &["task", "create", "child"]);
    assert!(child_output.contains("Created task 2: child"));

    let status_output = run_ok(&repo_root, &["task", "status"]);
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

    run_ok(&repo_root, &["task", "create", "child", "two"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["do", "child", "two"]);
    run_ok(&repo_root, &["done"]);
    run_ok(&repo_root, &["task", "accept", "2"]);

    run_ok(&repo_root, &["task", "start", "1"]);
    run_ok(&repo_root, &["task", "create", "child", "three"]);
    run_ok(&repo_root, &["task", "start", "3"]);
    run_ok(&repo_root, &["do", "child", "three"]);
    run_ok(&repo_root, &["done"]);
    run_ok(&repo_root, &["task", "accept", "3"]);

    run_ok(&repo_root, &["rollup", "2", "3"]);
    run_ok(&repo_root, &["task", "start", "1"]);

    let status_output = run_ok(&repo_root, &["task", "status"]);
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
