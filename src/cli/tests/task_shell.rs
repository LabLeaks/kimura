/**
@module KIMURA.TESTS.SHELL
Integration tests that verify shell-preset task launch behavior without relying on parent-shell mutation.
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

// @verifies TASK_LAUNCH.WORK.REJECTS_MISSING_WORK_CONFIG
#[test]
fn task_work_rejects_human_only_tasks() {
    let repo_root = unique_temp_dir("task-work-human-only");
    init_started_task(&repo_root, "1");

    let output = run_err(&repo_root, &["task", "work", "1"]);
    assert!(output.contains("task 1 has no configured work launcher"));
    assert!(output.contains("human-only for ordinary work"));
}

// @verifies TASK_LAUNCH.REVIEW.REJECTS_MISSING_REVIEW_CONFIG
#[test]
fn task_review_rejects_human_only_review_tasks() {
    let repo_root = unique_temp_dir("task-review-human-only");
    init_started_task(&repo_root, "1");

    let output = run_err(&repo_root, &["task", "review", "1"]);
    assert!(output.contains("task 1 has no configured review launcher"));
    assert!(output.contains("human-only for review work"));
}

fn run_shell_preset_work_session(repo_root: &std::path::Path) -> std::process::Output {
    let shell_script = repo_root.join("fake-shell-work.sh");
    write_executable_script(
        &shell_script,
        r#"#!/bin/sh
printf 'PWD=%s\n' "$(pwd -P)"
printf 'WORKSPACE=%s\n' "${KIMURA_WORKSPACE_NAME:-}"
printf 'SESSION_ID=%s\n' "${KIMURA_SESSION_ID:-}"
printf 'WORK_PACKET=%s\n' "${KIMURA_WORK_PACKET_PATH:-}"
printf 'PACKET=%s\n' "${KIMURA_REVIEW_PACKET_PATH:-}"
printf 'DIFF=%s\n' "${KIMURA_REVIEW_DIFF_PATH:-}"
"$KIMURA_TEST_BINARY" do shell-work >/dev/null
"$KIMURA_TEST_BINARY" done >/dev/null
"#,
    );
    run_ok_with_owned_env(
        repo_root,
        &["task", "work", "2"],
        &[
            ("SHELL".to_string(), shell_script.display().to_string()),
            (
                "KIMURA_TEST_BINARY".to_string(),
                binary_path().display().to_string(),
            ),
        ],
    )
}

fn assert_shell_work_session_enters_task_two(
    repo_root: &std::path::Path,
    output: &std::process::Output,
) {
    let expected_workspace_root = managed_workspace_path(repo_root, "2");
    assert!(output.status.success(), "{}", combined_output(output));
    assert!(stderr(output).contains("Task work: 2 using preset shell in workspace task-2"));
    assert_eq!(
        normalized_stdout_path(output, "PWD"),
        normalized_path_string(&expected_workspace_root)
    );
    assert_eq!(stdout_value(output, "WORKSPACE"), "task-2");
    let work_packet = stdout_value(output, "WORK_PACKET");
    assert!(Path::new(&work_packet).exists());
    assert!(std::fs::read_to_string(&work_packet)
        .expect("read work packet")
        .contains("Task execution packet: 2"));
    assert_eq!(stdout_value(output, "PACKET"), "");
    assert_eq!(stdout_value(output, "DIFF"), "");
    assert_eq!(
        stdout_value(output, "SESSION_ID"),
        session_id_for_workspace(&expected_workspace_root)
            .expect("expected active session id for work workspace")
    );
}

fn init_shell_work_task() -> std::path::PathBuf {
    let repo_root = unique_temp_dir("task-work-shell");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "shell", "work", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "shell");
    repo_root
}

fn set_repo_default_preset(
    repo_root: &std::path::Path,
    key: &str,
    value: &str,
) {
    let config_path = repo_root.join("kimura.toml");
    let config = std::fs::read_to_string(&config_path).expect("read config");
    let needle = format!("{key} = \"\"");
    let rewritten = config.replace(&needle, &format!("{key} = \"{value}\""));
    std::fs::write(&config_path, rewritten).expect("write config");
}

// @verifies TASK_LAUNCH.WORK.USES_TASK_WORK_CONFIG
#[test]
fn task_work_uses_the_task_owned_work_config() {
    let repo_root = init_shell_work_task();
    set_repo_default_preset(&repo_root, "work_preset", "editor");
    let shell_script = repo_root.join("fake-shell-work-config.sh");
    write_executable_script(
        &shell_script,
        r#"#!/bin/sh
printf 'LAUNCHER=shell\n'
"$KIMURA_TEST_BINARY" do shell-work >/dev/null
"$KIMURA_TEST_BINARY" done >/dev/null
"#,
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[
            ("SHELL".to_string(), shell_script.display().to_string()),
            (
                "KIMURA_TEST_BINARY".to_string(),
                binary_path().display().to_string(),
            ),
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Task work: 2 using preset shell"));
    assert!(stdout(&output).contains("LAUNCHER=shell"));
}

// @verifies TASK_LAUNCH.WORK.STARTS_OR_RESUMES_TASK_BEFORE_LAUNCH
#[test]
fn task_work_starts_the_task_before_launching_shell_work() {
    let repo_root = init_shell_work_task();
    let shell_script = repo_root.join("fake-shell-work-started.sh");
    write_executable_script(
        &shell_script,
        r#"#!/bin/sh
printf 'STATUS=%s\n' "$("$KIMURA_TEST_BINARY" task status | tr '\n' '|')"
"$KIMURA_TEST_BINARY" do shell-work >/dev/null
"$KIMURA_TEST_BINARY" done >/dev/null
"#,
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[
            ("SHELL".to_string(), shell_script.display().to_string()),
            (
                "KIMURA_TEST_BINARY".to_string(),
                binary_path().display().to_string(),
            ),
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stdout(&output).contains("Active task: 2"));
    assert!(stdout(&output).contains("Workspace: task-2"));
}

// @verifies TASK_LAUNCH.PRESETS.SHELL.SPAWNS_TASK_CONTEXT_SHELL
#[test]
fn shell_preset_spawns_task_context_shell_for_work() {
    let repo_root = init_shell_work_task();
    let sentinel = repo_root.join("work-shell-sentinel");
    let shell_script = repo_root.join("fake-shell-work-spawn.sh");
    write_executable_script(
        &shell_script,
        &format!(
            "#!/bin/sh\nprintf spawned > {}\n\"$KIMURA_TEST_BINARY\" do shell-work >/dev/null\n\"$KIMURA_TEST_BINARY\" done >/dev/null\n",
            sentinel.display()
        ),
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[
            ("SHELL".to_string(), shell_script.display().to_string()),
            (
                "KIMURA_TEST_BINARY".to_string(),
                binary_path().display().to_string(),
            ),
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(sentinel.exists());
}

// @verifies TASK_LAUNCH.WORK.RUNS_CONFIGURED_LAUNCHER_IN_TASK_CONTEXT
#[test]
fn shell_work_launch_runs_configured_launcher_in_task_context() {
    let repo_root = init_shell_work_task();
    let output = run_shell_preset_work_session(&repo_root);
    assert_shell_work_session_enters_task_two(&repo_root, &output);
}

fn run_shell_preset_review_session(repo_root: &std::path::Path) -> std::process::Output {
    let shell_script = repo_root.join("fake-shell-review.sh");
    write_executable_script(
        &shell_script,
        r#"#!/bin/sh
printf 'PWD=%s\n' "$(pwd -P)"
printf 'WORKSPACE=%s\n' "${KIMURA_WORKSPACE_NAME:-}"
printf 'SESSION_ID=%s\n' "${KIMURA_SESSION_ID:-}"
printf 'PACKET=%s\n' "${KIMURA_REVIEW_PACKET_PATH:-}"
printf 'DIFF=%s\n' "${KIMURA_REVIEW_DIFF_PATH:-}"
"#,
    );
    run_ok_with_owned_env(
        repo_root,
        &["task", "review", "2"],
        &[("SHELL".to_string(), shell_script.display().to_string())],
    )
}

fn assert_shell_review_session_enters_task_two(
    repo_root: &std::path::Path,
    output: &std::process::Output,
) {
    let expected_workspace_root = managed_workspace_path(repo_root, "2");
    assert!(output.status.success(), "{}", combined_output(output));
    assert!(stderr(output).contains("Task review: 2 using preset shell in workspace task-2"));
    assert_eq!(
        normalized_stdout_path(output, "PWD"),
        normalized_path_string(&expected_workspace_root)
    );
    assert_eq!(stdout_value(output, "WORKSPACE"), "task-2");
    let packet_path = stdout_value(output, "PACKET");
    let diff_path = stdout_value(output, "DIFF");
    assert!(Path::new(&packet_path).exists());
    assert!(Path::new(&diff_path).exists());
    assert!(std::fs::read_to_string(&packet_path)
        .expect("read review packet")
        .contains("Task review packet: 2"));
    assert_eq!(
        stdout_value(output, "SESSION_ID"),
        session_id_for_workspace(&expected_workspace_root)
            .expect("expected active session id for review workspace")
    );
}

fn init_shell_review_task() -> std::path::PathBuf {
    let repo_root = unique_temp_dir("task-review-shell");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "shell", "review", "--root"]);
    set_task_launch_config(&repo_root, "2", "review", "shell");
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["task", "pause", "2"]);
    repo_root
}

// @verifies TASK_LAUNCH.REVIEW.USES_TASK_REVIEW_CONFIG
#[test]
fn task_review_uses_the_task_owned_review_config() {
    let repo_root = init_shell_review_task();
    set_repo_default_preset(&repo_root, "review_preset", "editor");
    let shell_script = repo_root.join("fake-shell-review-config.sh");
    write_executable_script(
        &shell_script,
        r#"#!/bin/sh
printf 'LAUNCHER=shell\n'
"#,
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "review", "2"],
        &[("SHELL".to_string(), shell_script.display().to_string())],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Task review: 2 using preset shell"));
    assert!(stdout(&output).contains("LAUNCHER=shell"));
}

// @verifies TASK_LAUNCH.REVIEW.STARTS_OR_RESUMES_TASK_BEFORE_LAUNCH
#[test]
fn task_review_resumes_the_task_before_launching_shell_review() {
    let repo_root = init_shell_review_task();
    let shell_script = repo_root.join("fake-shell-review-resume.sh");
    write_executable_script(
        &shell_script,
        r#"#!/bin/sh
printf 'STATUS=%s\n' "$("$KIMURA_TEST_BINARY" task status | tr '\n' '|')"
"#,
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "review", "2"],
        &[
            ("SHELL".to_string(), shell_script.display().to_string()),
            (
                "KIMURA_TEST_BINARY".to_string(),
                binary_path().display().to_string(),
            ),
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stdout(&output).contains("Active task: 2"));
    assert!(stdout(&output).contains("Workspace: task-2"));
}

// @verifies TASK_LAUNCH.PRESETS.SHELL.SPAWNS_TASK_CONTEXT_SHELL
#[test]
fn shell_preset_spawns_task_context_shell_for_review() {
    let repo_root = init_shell_review_task();
    let sentinel = repo_root.join("review-shell-sentinel");
    let shell_script = repo_root.join("fake-shell-review-spawn.sh");
    write_executable_script(
        &shell_script,
        &format!("#!/bin/sh\nprintf spawned > {}\n", sentinel.display()),
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "review", "2"],
        &[("SHELL".to_string(), shell_script.display().to_string())],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(sentinel.exists());
}

// @verifies TASK_LAUNCH.REVIEW.RUNS_CONFIGURED_LAUNCHER_IN_TASK_CONTEXT
#[test]
fn shell_review_launch_runs_configured_launcher_in_task_context() {
    let repo_root = init_shell_review_task();
    let output = run_shell_preset_review_session(&repo_root);
    assert_shell_review_session_enters_task_two(&repo_root, &output);
}

// @verifies TASK_LAUNCH.REVIEW.MATERIALIZES_REVIEW_PACKET_AND_DIFF
#[test]
fn shell_review_launch_materializes_review_packet_and_diff() {
    let repo_root = init_shell_review_task();
    let output = run_shell_preset_review_session(&repo_root);
    assert!(output.status.success(), "{}", combined_output(&output));
    let packet_path = stdout_value(&output, "PACKET");
    let diff_path = stdout_value(&output, "DIFF");
    assert!(Path::new(&packet_path).exists());
    assert!(Path::new(&diff_path).exists());
    assert!(std::fs::read_to_string(&packet_path)
        .expect("read review packet")
        .contains("Task review packet: 2"));
}

// @verifies LIFECYCLE.TASK_START.DOES_NOT_ENTER_WORK_SURFACE
#[test]
fn task_start_does_not_launch_the_configured_work_surface() {
    let repo_root = unique_temp_dir("shell-start-no-launch");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "shell", "start", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "shell");
    let sentinel = repo_root.join("start-launch-sentinel");
    let shell_script = repo_root.join("fake-shell-start-no-launch.sh");
    write_executable_script(
        &shell_script,
        &format!("#!/bin/sh\nprintf launched > {}\n", sentinel.display()),
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "start", "2"],
        &[("SHELL".to_string(), shell_script.display().to_string())],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stdout(&output).contains("Started task 2 in workspace task-2"));
    assert!(!sentinel.exists());
}

// @verifies TASK_WORKSPACE.CREDENTIALS.IMPLICIT_SESSION_AUTHORITY
#[test]
fn task_work_shell_preset_establishes_implicit_session_authority() {
    let repo_root = init_shell_work_task();
    let shell_script = repo_root.join("fake-shell-authority.sh");
    write_executable_script(
        &shell_script,
        r#"#!/bin/sh
"$KIMURA_TEST_BINARY" do implicit-authority >/dev/null
"$KIMURA_TEST_BINARY" done >/dev/null
printf 'WORKSPACE=%s\n' "${KIMURA_WORKSPACE_NAME:-}"
"#,
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[
            ("SHELL".to_string(), shell_script.display().to_string()),
            (
                "KIMURA_TEST_BINARY".to_string(),
                binary_path().display().to_string(),
            ),
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stdout(&output).contains("WORKSPACE=task-2"));
}

// @verifies LIFECYCLE.TASK_RESUME.DOES_NOT_ENTER_WORK_SURFACE
#[test]
fn task_resume_does_not_launch_the_configured_work_surface() {
    let repo_root = unique_temp_dir("shell-resume-no-launch");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "shell", "resume", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "shell");
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["task", "pause", "2"]);
    let sentinel = repo_root.join("resume-launch-sentinel");
    let shell_script = repo_root.join("fake-shell-resume-no-launch.sh");
    write_executable_script(
        &shell_script,
        &format!("#!/bin/sh\nprintf launched > {}\n", sentinel.display()),
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "resume", "2"],
        &[("SHELL".to_string(), shell_script.display().to_string())],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stdout(&output).contains("Resumed task 2 in workspace task-2"));
    assert!(!sentinel.exists());
}

// @verifies TASK_WORKSPACE.PATH.HUMANS_AND_TOOLS_SHARE_TASK_WORKSPACE_ROOT
#[test]
fn launched_shell_uses_the_same_task_workspace_root_shape_as_follow_on_commands() {
    let repo_root = unique_temp_dir("shell-shared-path-shape");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "shell", "status", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "shell");
    let expected_workspace_root = managed_workspace_path(&repo_root, "2");

    let shell_script = repo_root.join("fake-shell-path-shape.sh");
    write_executable_script(
        &shell_script,
        r#"#!/bin/sh
printf 'PWD=%s\n' "$(pwd -P)"
printf 'WORKSPACE=%s\n' "${KIMURA_WORKSPACE_NAME:-}"
printf 'SESSION_ID=%s\n' "${KIMURA_SESSION_ID:-}"
printf 'STATUS_EQ=%s\n' "$([ "$("$KIMURA_TEST_BINARY" status)" = "$("$KIMURA_TEST_BINARY" task status)" ] && printf 1 || printf 0)"
"$KIMURA_TEST_BINARY" task status
"#,
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[
            ("SHELL".to_string(), shell_script.display().to_string()),
            (
                "KIMURA_TEST_BINARY".to_string(),
                binary_path().display().to_string(),
            ),
        ],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&expected_workspace_root)
    );
    assert_eq!(stdout_value(&output, "WORKSPACE"), "task-2");
    assert_eq!(
        stdout_value(&output, "SESSION_ID"),
        session_id_for_workspace(&expected_workspace_root)
            .expect("expected session id for managed workspace after launch")
    );
    assert_eq!(stdout_value(&output, "STATUS_EQ"), "1");
    assert!(stdout(&output).contains("Workspace: task-2"));
    assert!(stdout(&output).contains("Active task: 2"));
}

#[test]
fn repo_default_work_and_review_presets_launch_without_task_edits() {
    let repo_root = unique_temp_dir("shell-repo-default-launch");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let config_path = repo_root.join("kimura.toml");
    let config = std::fs::read_to_string(&config_path).expect("read config");
    let rewritten = config
        .replace("work_preset = \"\"", "work_preset = \"shell\"")
        .replace("review_preset = \"shell\"", "review_preset = \"editor\"")
        .replace("review_preset = \"\"", "review_preset = \"editor\"");
    std::fs::write(&config_path, rewritten).expect("write config");

    run_ok(
        &repo_root,
        &["task", "create", "--root", "defaults", "launch"],
    );

    let shell_script = repo_root.join("fake-default-work-shell.sh");
    write_executable_script(
        &shell_script,
        r#"#!/bin/sh
printf 'PWD=%s\n' "$(pwd -P)"
printf 'WORKSPACE=%s\n' "${KIMURA_WORKSPACE_NAME:-}"
"#,
    );
    let work = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "1"],
        &[("SHELL".to_string(), shell_script.display().to_string())],
    );
    assert!(stderr(&work).contains("Task work: 1 using preset shell"));
    assert_eq!(stdout_value(&work, "WORKSPACE"), "task-1");

    run_ok(&repo_root, &["task", "pause", "1"]);

    let editor_script = repo_root.join("fake-default-review-editor.sh");
    write_executable_script(
        &editor_script,
        r#"#!/bin/sh
printf 'ARG1=%s\n' "${1:-}"
printf 'PACKET=%s\n' "${KIMURA_REVIEW_PACKET_PATH:-}"
"#,
    );
    let review = run_ok_with_owned_env(
        &repo_root,
        &["task", "review", "1"],
        &[("VISUAL".to_string(), editor_script.display().to_string())],
    );
    assert!(stderr(&review).contains("Task review: 1 using preset editor"));
    let packet_path = stdout_value(&review, "PACKET");
    assert!(Path::new(&packet_path).exists());
    assert_eq!(
        normalized_stdout_path(&review, "ARG1"),
        normalized_path_string(Path::new(&packet_path))
    );
}
