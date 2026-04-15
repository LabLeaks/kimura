/**
@module KIMURA.TESTS.HARNESS_BOUNDARY
Integration tests that verify repo-local kimura state is not guarded by an extra in-process sandbox layer.
*/
// @fileimplements KIMURA.TESTS.HARNESS_BOUNDARY
mod common;

use std::fs;

use common::*;

#[test]
fn repo_root_harness_commands_do_not_smuggle_active_task_context() {
    let repo_root = unique_temp_dir("harness-boundary-root-routing");
    init_started_task(&repo_root, "1");

    let output = run_err(&repo_root, &["do", "boundary", "probe"]);
    assert!(
        output.contains("No active kimura task for workspace: default")
            || output.contains("workspace has no active task: default")
            || output.contains("requires an active task-workspace session credential")
    );
}

// @verifies TASK_WORKSPACE.HARNESS.KIMURA_DOES_NOT_ENFORCE_REPO_LOCAL_STATE_SANDBOX
#[test]
fn kimura_core_does_not_impose_a_second_sandbox_on_repo_local_state() {
    let repo_root = unique_temp_dir("harness-boundary");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "boundary", "probe"]);

    let task_file_raw = fs::read_to_string(repo_root.join(".kimura").join("tasks").join("1.toml"))
        .expect("failed to read repo-local task state");
    assert!(task_file_raw.contains("title = \"spec task\""));

    let workspace_state_raw = fs::read_to_string(
        repo_root
            .join(".kimura")
            .join("workspaces")
            .join("task-1.toml"),
    )
    .expect("failed to read repo-local workspace binding state");
    assert!(workspace_state_raw.contains("task_id = \"1\""));

    let marker = repo_root
        .join(".kimura")
        .join("runtime")
        .join("harness-boundary-marker");
    fs::create_dir_all(
        marker
            .parent()
            .expect("marker path should have a runtime parent"),
    )
    .expect("failed to create repo-local runtime directory");
    fs::write(&marker, "marker\n").expect("failed to write repo-local runtime marker");
    assert_eq!(
        fs::read_to_string(&marker).expect("failed to read repo-local runtime marker"),
        "marker\n"
    );
}
