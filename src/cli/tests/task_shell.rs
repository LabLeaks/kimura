/**
@module KIMURA.TESTS.SHELL
Integration tests that verify shell init, shell handoff, and task workspace entry and exit behavior.
*/
// @fileimplements KIMURA.TESTS.SHELL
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

// @verifies TASK_WORKSPACE.CREDENTIALS.IMPLICIT_SESSION_AUTHORITY
#[test]
fn task_start_shell_handoff_establishes_implicit_session_authority() {
    let repo_root = unique_temp_dir("shell-start-implicit-authority");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "shell", "authority", "--root"],
    );

    let output = run_kimura_shell_session(
        &repo_root,
        &[
            "kimura task start 2 >/dev/null",
            "kimura do implicit-authority >/dev/null",
            "kimura done >/dev/null",
            "printf 'WORKSPACE=%s\\n' \"$KIMURA_WORKSPACE_NAME\"",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stdout(&output).contains("WORKSPACE=task-2"));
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
    let expected_workspace_root = managed_workspace_path(&repo_root, "2");

    let output = run_kimura_shell_session(
        &repo_root,
        &[
            "kimura task start 2 >/dev/null",
            "printf 'PWD=%s\\n' \"$(pwd -P)\"",
            "printf 'WORKSPACE=%s\\n' \"$KIMURA_WORKSPACE_NAME\"",
            "printf 'SESSION=%s\\n' \"$KIMURA_SESSION_CREDENTIAL_PATH\"",
            "if [ \"$(kimura status)\" = \"$(kimura task status)\" ]; then printf 'STATUS_EQ=1\\n'; else printf 'STATUS_EQ=0\\n'; fi",
            "kimura task status",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&expected_workspace_root)
    );
    assert_eq!(stdout_value(&output, "WORKSPACE"), "task-2");
    let expected_session = session_credential_for_workspace(&expected_workspace_root)
        .expect("expected session credential for managed workspace after shell handoff");
    assert_eq!(
        Path::new(&stdout_value(&output, "SESSION")),
        expected_session.as_path()
    );
    assert_eq!(stdout_value(&output, "STATUS_EQ"), "1");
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
            "if [ \"$(kimura status)\" = \"$(kimura task status)\" ]; then printf 'STATUS_EQ=1\\n'; else printf 'STATUS_EQ=0\\n'; fi",
            "kimura task status",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Paused task 2 in workspace task-2"));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&repo_root)
    );
    assert_eq!(stdout_value(&output, "WORKSPACE"), "");
    assert_eq!(stdout_value(&output, "SESSION"), "");
    assert_eq!(stdout_value(&output, "STATUS_EQ"), "1");
    assert!(stdout(&output).contains("No active kimura task for workspace: default"));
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
            "if [ \"$(kimura status)\" = \"$(kimura task status)\" ]; then printf 'STATUS_EQ=1\\n'; else printf 'STATUS_EQ=0\\n'; fi",
            "kimura task status",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Task cancel result: 2"));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&repo_root)
    );
    assert_eq!(stdout_value(&output, "WORKSPACE"), "");
    assert_eq!(stdout_value(&output, "SESSION"), "");
    assert_eq!(stdout_value(&output, "STATUS_EQ"), "1");
    assert!(stdout(&output).contains("No active kimura task for workspace: default"));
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

// @verifies LIFECYCLE.SHELL_INIT.ACCEPTS_PATH_STYLE_SUPPORTED_SHELLS
#[test]
fn shell_init_accepts_common_path_style_shell_names() {
    let repo_root = unique_temp_dir("shell-init-path-style");
    init_started_task(&repo_root, "1");

    let output = run_cli(&repo_root, &["shell", "init", "/bin/bash"]);
    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stdout(&output).contains("kimura() {"));
}
