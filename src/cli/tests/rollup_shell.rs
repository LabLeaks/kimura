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

// @verifies LIFECYCLE.ROLLUP.SHELL_HANDOFF_ENTERS_PARENT_TASK_WORKSPACE
#[test]
fn rollup_into_parent_hands_the_shell_into_the_parent_task_workspace() {
    let repo_root = unique_temp_dir("rollup-shell-parent");
    init_started_task(&repo_root, "1");

    run_ok(
        &repo_root,
        &["task", "create", "--parent", "1", "child", "two"],
    );
    let (child_home, child_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&child_home, &["do", "child", "two"], &child_env);
    run_ok_in_with_owned_env(&child_home, &["done"], &child_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    let parent_home = managed_workspace_path(&repo_root, "1");
    let output = run_kimura_shell_session(
        &repo_root,
        &[
            "kimura rollup 2",
            "printf 'PWD=%s\\n' \"$(pwd -P)\"",
            "printf 'WORKSPACE=%s\\n' \"$KIMURA_WORKSPACE_NAME\"",
            "printf 'SESSION=%s\\n' \"$KIMURA_SESSION_CREDENTIAL_PATH\"",
            "if [ \"$(kimura status)\" = \"$(kimura task status)\" ]; then printf 'STATUS_EQ=1\\n'; else printf 'STATUS_EQ=0\\n'; fi",
            "kimura do post-rollup-parent >/dev/null",
            "kimura done >/dev/null",
            "kimura task status",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Included tasks: 2"));
    assert!(stderr(&output).contains("Target task: 1"));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&parent_home)
    );
    assert_eq!(stdout_value(&output, "WORKSPACE"), "task-1");
    let exported_session = Path::new(&stdout_value(&output, "SESSION")).to_path_buf();
    assert!(exported_session.exists());
    assert_eq!(
        exported_session,
        session_credential_for_workspace(&parent_home)
            .expect("expected active session credential for rolled-up parent workspace")
    );
    assert_eq!(stdout_value(&output, "STATUS_EQ"), "1");
    assert!(stdout(&output).contains("Workspace: task-1"));
    assert!(stdout(&output).contains("Active task: 1"));
}

// @verifies LIFECYCLE.ROLLUP.SHELL_HANDOFF_RETURNS_TO_BASE_WORKSPACE
#[test]
fn rollup_onto_base_returns_the_shell_to_the_base_workspace() {
    let repo_root = unique_temp_dir("rollup-shell-base");
    init_started_task(&repo_root, "1");
    let rollup_base = revision_change_id(&repo_root, "@-");
    set_rollup_base(&repo_root, &rollup_base);

    run_ok_in_active_workspace(&repo_root, &["do", "top", "level"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);
    run_ok(&repo_root, &["task", "accept", "1"]);

    let output = run_kimura_shell_session(
        &repo_root,
        &[
            "kimura rollup 1",
            "printf 'PWD=%s\\n' \"$(pwd -P)\"",
            "printf 'WORKSPACE=%s\\n' \"${KIMURA_WORKSPACE_NAME:-}\"",
            "printf 'SESSION=%s\\n' \"${KIMURA_SESSION_CREDENTIAL_PATH:-}\"",
            "if [ \"$(kimura status)\" = \"$(kimura task status)\" ]; then printf 'STATUS_EQ=1\\n'; else printf 'STATUS_EQ=0\\n'; fi",
            "if kimura do post-rollup-base >/dev/null 2>&1; then printf 'DO_OK=1\\n'; else printf 'DO_OK=0\\n'; fi",
            "kimura task status",
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Included tasks: 1"));
    assert!(stderr(&output).contains(&format!("Base: {rollup_base}")));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&repo_root)
    );
    assert_eq!(stdout_value(&output, "WORKSPACE"), "");
    assert_eq!(stdout_value(&output, "SESSION"), "");
    assert_eq!(stdout_value(&output, "STATUS_EQ"), "1");
    assert_eq!(stdout_value(&output, "DO_OK"), "0");
    assert!(stdout(&output).contains("No active kimura task for workspace: default"));
}
