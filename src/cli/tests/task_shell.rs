/**
@module KIMURA.TESTS.SHELL
Integration tests that verify shell init, shell handoff, and task workspace entry and exit behavior.
*/
// @implements KIMURA.TESTS.SHELL
mod common;

use std::path::Path;

use common::*;

fn stdout(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn normalized_stdout_path(output: &std::process::Output, key: &str) -> String {
    let stdout = stdout(output);
    let value = stdout
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key}=")))
        .unwrap_or_else(|| panic!("missing {key} line in output:\n{}", combined_output(output)));
    normalized_path_string(Path::new(value))
}

fn stdout_value(output: &std::process::Output, key: &str) -> String {
    let stdout = stdout(output);
    stdout
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key}=")))
        .unwrap_or_else(|| panic!("missing {key} line in output:\n{}", combined_output(output)))
        .to_string()
}

// @verifies TASK_WORKSPACE.PATH.START_HANDOFF_ENTERS_EXPLICIT_TASK_WORKSPACE
#[test]
fn task_start_shell_handoff_enters_the_explicit_task_workspace_path() {
    let repo_root = unique_temp_dir("shell-start-path");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "shell", "workspace", "--root"],
    );

    let expected_workspace_root = managed_workspace_path(&repo_root, "2");
    let output = run_kimura_shell_session(
        &repo_root,
        &[
            "kimura task start 2",
            "kimura do shell-start >/dev/null",
            "kimura done >/dev/null",
            "printf 'PWD=%s\\n' \"$(pwd -P)\"",
            "printf 'WORKSPACE=%s\\n' \"$KIMURA_WORKSPACE_NAME\"",
            "printf 'SESSION=%s\\n' \"$KIMURA_SESSION_CREDENTIAL_PATH\"",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Started task 2 in workspace task-2"));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&expected_workspace_root)
    );
    assert!(stdout(&output).contains("WORKSPACE=task-2"));
    let exported_session = Path::new(&stdout_value(&output, "SESSION")).to_path_buf();
    assert!(exported_session.exists());
    assert_eq!(
        exported_session,
        session_credential_for_workspace(&expected_workspace_root)
            .expect("expected active session credential for started workspace")
    );
}

// @verifies TASK_WORKSPACE.PATH.RESUME_HANDOFF_ENTERS_EXPLICIT_TASK_WORKSPACE
#[test]
fn task_resume_shell_handoff_enters_the_explicit_task_workspace_path() {
    let repo_root = unique_temp_dir("shell-resume-path");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "shell", "resume", "--root"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["task", "pause", "2"]);

    let expected_workspace_root = managed_workspace_path(&repo_root, "2");
    let output = run_kimura_shell_session(
        &repo_root,
        &[
            "kimura task resume 2",
            "kimura do shell-resume >/dev/null",
            "kimura done >/dev/null",
            "printf 'PWD=%s\\n' \"$(pwd -P)\"",
            "printf 'WORKSPACE=%s\\n' \"$KIMURA_WORKSPACE_NAME\"",
            "printf 'SESSION=%s\\n' \"$KIMURA_SESSION_CREDENTIAL_PATH\"",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Resumed task 2 in workspace task-2"));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&expected_workspace_root)
    );
    assert!(stdout(&output).contains("WORKSPACE=task-2"));
    let exported_session = Path::new(&stdout_value(&output, "SESSION")).to_path_buf();
    assert!(exported_session.exists());
    assert_eq!(
        exported_session,
        session_credential_for_workspace(&expected_workspace_root)
            .expect("expected active session credential for resumed workspace")
    );
}

// @verifies TASK_WORKSPACE.PATH.HUMANS_AND_AGENTS_SHARE_TASK_WORKSPACE_SHAPE
#[test]
fn shell_handoff_path_shape_matches_follow_on_task_commands() {
    let repo_root = unique_temp_dir("shell-shared-path-shape");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "shell", "status", "--root"]);

    let output = run_kimura_shell_session(
        &repo_root,
        &["kimura task start 2 >/dev/null", "kimura task status"],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stdout(&output).contains("Workspace: task-2"));
    assert!(stdout(&output).contains("Active task: 2"));
}

// @verifies LIFECYCLE.TASK_PAUSE.SHELL_HANDOFF_EXITS_CURRENT_TASK_WORKSPACE
#[test]
fn task_pause_shell_handoff_exits_the_current_task_workspace() {
    let repo_root = unique_temp_dir("shell-pause-exit");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "shell", "pause", "--root"]);

    let managed_root = managed_workspace_path(&repo_root, "2");
    let output = run_kimura_shell_session(
        &repo_root,
        &[
            "kimura task start 2 >/dev/null",
            "kimura task pause 2",
            "printf 'PWD=%s\\n' \"$(pwd -P)\"",
            "printf 'WORKSPACE=%s\\n' \"${KIMURA_WORKSPACE_NAME:-}\"",
            "printf 'SESSION=%s\\n' \"${KIMURA_SESSION_CREDENTIAL_PATH:-}\"",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Paused task 2 in workspace task-2"));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&repo_root)
    );
    assert!(stdout(&output).contains("WORKSPACE="));
    assert!(stdout(&output).contains("SESSION="));
    assert!(managed_root.exists());
}

// @verifies LIFECYCLE.TASK_CANCEL.SHELL_HANDOFF_EXITS_REMOVED_TASK_WORKSPACE
#[test]
fn task_cancel_shell_handoff_exits_before_removing_the_task_workspace() {
    let repo_root = unique_temp_dir("shell-cancel-exit");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "shell", "cancel", "--root"]);

    let managed_root = managed_workspace_path(&repo_root, "2");
    let output = run_kimura_shell_session(
        &repo_root,
        &[
            "kimura task start 2 >/dev/null",
            "kimura task cancel 2",
            "printf 'PWD=%s\\n' \"$(pwd -P)\"",
            "printf 'WORKSPACE=%s\\n' \"${KIMURA_WORKSPACE_NAME:-}\"",
            "printf 'SESSION=%s\\n' \"${KIMURA_SESSION_CREDENTIAL_PATH:-}\"",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Task cancel result: 2"));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&repo_root)
    );
    assert!(stdout(&output).contains("WORKSPACE="));
    assert!(stdout(&output).contains("SESSION="));
    assert!(!managed_root.exists());
}

// @verifies LIFECYCLE.SHELL_INIT.WRITES_ONLY_SHELL_CODE_TO_STDOUT
#[test]
fn shell_init_prints_only_shell_code_to_stdout() {
    let repo_root = unique_temp_dir("shell-init-stdout");
    init_started_task(&repo_root, "1");

    let output = run_cli(&repo_root, &["shell", "init", "bash"]);
    assert!(output.status.success(), "{}", combined_output(&output));

    let stdout = stdout(&output);
    let stderr = stderr(&output);
    assert!(stdout.contains("kimura() {"));
    assert!(!stdout.contains("Add this to your shell startup"));
    assert!(stderr.is_empty());
}
