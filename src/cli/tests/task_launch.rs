/**
@module KIMURA.TESTS.TASK_LAUNCH
Integration tests that verify non-shell task launch presets run in the prepared task context.
*/
// @fileimplements KIMURA.TESTS.TASK_LAUNCH
mod common;

use std::path::Path;

use common::*;

fn stdout(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn stdout_value(output: &std::process::Output, key: &str) -> String {
    let stdout = stdout(output);
    stdout
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key}=")))
        .unwrap_or_else(|| panic!("missing {key} line in output:\n{}", combined_output(output)))
        .to_string()
}

fn output_value(output: &str, key: &str) -> String {
    output
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key}=")))
        .unwrap_or_else(|| panic!("missing {key} line in output:\n{output}"))
        .to_string()
}

fn normalized_stdout_path(output: &std::process::Output, key: &str) -> String {
    normalized_path_string(Path::new(&stdout_value(output, key)))
}

// @verifies TASK_WORKSPACE.CREDENTIALS.LAUNCHED_CONTEXT_EXPORTS_SESSION_ID_INSTEAD_OF_CREDENTIAL_PATH
#[test]
fn launched_work_context_exports_session_id_without_credential_path() {
    let repo_root = unique_temp_dir("task-work-session-id-env");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "custom", "work", "--root"]);
    set_task_launch_command(
        &repo_root,
        "2",
        "work",
        r#"printf 'SESSION_ID=%s\n' "${KIMURA_SESSION_ID:-}"; printf 'LEGACY=%s\n' "${KIMURA_SESSION_CREDENTIAL_PATH:-}"; printf 'WORK_PACKET=%s\n' "${KIMURA_WORK_PACKET_PATH:-}""#,
    );
    let expected_workspace_root = managed_workspace_path(&repo_root, "2");

    let output = run_ok(&repo_root, &["task", "work", "2"]);
    assert_eq!(
        output_value(&output, "SESSION_ID"),
        session_id_for_workspace(&expected_workspace_root).expect("expected active session id")
    );
    assert_eq!(output_value(&output, "LEGACY"), "");
    assert!(Path::new(&output_value(&output, "WORK_PACKET")).exists());
}

// @verifies TASK_LAUNCH.COMMANDS.CUSTOM_WORK_COMMAND_RUNS_IN_TASK_CONTEXT
#[test]
fn custom_work_command_runs_in_task_context() {
    let repo_root = unique_temp_dir("task-work-command");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "custom", "work", "--root"]);
    set_task_launch_command(
        &repo_root,
        "2",
        "work",
        r#"printf 'PWD=%s\n' "$(pwd -P)"; printf 'WORKSPACE=%s\n' "${KIMURA_WORKSPACE_NAME:-}"; printf 'SESSION_ID=%s\n' "${KIMURA_SESSION_ID:-}"; printf 'WORK_PACKET=%s\n' "${KIMURA_WORK_PACKET_PATH:-}""#,
    );
    let expected_workspace_root = managed_workspace_path(&repo_root, "2");

    let output = run_ok(&repo_root, &["task", "work", "2"]);
    assert!(output.contains("PWD="));
    assert!(output.contains("WORKSPACE=task-2"));
    assert!(output.contains("Task work: 2 using custom command in workspace task-2"));
    assert_eq!(
        normalized_path_string(Path::new(
            output
                .lines()
                .find_map(|line| line.strip_prefix("PWD="))
                .expect("missing PWD line")
        )),
        normalized_path_string(&expected_workspace_root)
    );
    let packet = output
        .lines()
        .find_map(|line| line.strip_prefix("WORK_PACKET="))
        .expect("missing WORK_PACKET line");
    assert!(Path::new(packet).exists(), "missing work packet:\n{output}");
    assert!(std::fs::read_to_string(packet)
        .expect("read work packet")
        .contains("Task execution packet: 2"));
}

// @verifies TASK_LAUNCH.COMMANDS.SPAWNED_COMMANDS_PRESERVE_EXIT_STATUS
#[test]
fn custom_work_command_preserves_nonzero_exit_status() {
    let repo_root = unique_temp_dir("task-work-command-exit-status");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "custom", "work", "--root"]);
    set_task_launch_command(&repo_root, "2", "work", "exit 200");

    let output = run_cli(&repo_root, &["task", "work", "2"]);
    assert_eq!(output.status.code(), Some(200));
}

// @verifies TASK_LAUNCH.CONFIG.WORK_SUPPORTS_PRESET_OR_COMMAND
#[test]
fn task_work_config_supports_preset_or_command() {
    let repo_root = unique_temp_dir("task-work-config-supports-preset-or-command");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "custom", "work", "--root"]);
    set_task_launch_command(&repo_root, "2", "work", r#"printf 'KIND=command\n'"#);
    run_ok(&repo_root, &["task", "create", "shell", "work", "--root"]);
    set_task_launch_config(&repo_root, "3", "work", "shell");
    let shell_script = repo_root.join("fake-shell-work-kind.sh");
    write_executable_script(&shell_script, "#!/bin/sh\nprintf 'KIND=preset\\n'\n");

    let command_output = run_ok(&repo_root, &["task", "work", "2"]);
    let preset_output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "3"],
        &[("SHELL".to_string(), shell_script.display().to_string())],
    );

    assert!(command_output.contains("KIND=command"));
    assert!(stdout(&preset_output).contains("KIND=preset"));
}

// @verifies TASK_LAUNCH.PRESETS.CODEX.REJECTS_CROSS_SURFACE_PRESET_BINDINGS
#[test]
fn task_work_rejects_review_only_codex_preset() {
    let repo_root = unique_temp_dir("task-work-rejects-review-preset");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "cross", "surface", "--root"],
    );
    set_task_launch_config(&repo_root, "2", "work", "codex-review");

    let output = run_err(&repo_root, &["task", "work", "2"]);
    assert!(output.contains("task 2 has unsupported work preset: codex-review"));
}

// @verifies TASK_LAUNCH.PRESETS.CODEX.REJECTS_CROSS_SURFACE_PRESET_BINDINGS
#[test]
fn task_review_rejects_work_only_codex_preset() {
    let repo_root = unique_temp_dir("task-review-rejects-work-preset");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "cross", "surface", "--root"],
    );
    set_task_launch_config(&repo_root, "2", "review", "codex-work");

    let output = run_err(&repo_root, &["task", "review", "2"]);
    assert!(output.contains("task 2 has unsupported review preset: codex-work"));
}

// @verifies TASK_LAUNCH.WORK.MATERIALIZES_EXECUTION_PACKET
#[test]
fn task_work_materializes_execution_packet() {
    let repo_root = unique_temp_dir("task-work-packet");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "custom", "work", "--root"]);
    set_task_launch_command(
        &repo_root,
        "2",
        "work",
        r#"printf 'WORK_PACKET=%s\n' "${KIMURA_WORK_PACKET_PATH:-}""#,
    );

    let output = run_ok(&repo_root, &["task", "work", "2"]);
    let packet = output
        .lines()
        .find_map(|line| line.strip_prefix("WORK_PACKET="))
        .expect("missing WORK_PACKET line");
    assert!(Path::new(packet).exists(), "missing work packet:\n{output}");
    let contents = std::fs::read_to_string(packet).expect("read work packet");
    assert!(contents.contains("Task execution packet: 2"));
    assert!(contents.contains("Task: 2 custom work"));
}

// @verifies TASK_LAUNCH.WORK.EXPORTS_REVISION_PACKET_WHEN_PRESENT
#[test]
fn task_work_exports_revision_packet_when_present() {
    let repo_root = unique_temp_dir("task-work-revision-packet");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "custom", "work", "--root"]);
    set_task_acceptance(
        &repo_root,
        "2",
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
    run_err(&repo_root, &["task", "check", "2"]);
    set_task_launch_command(
        &repo_root,
        "2",
        "work",
        r#"printf 'REVISION_PACKET=%s\n' "${KIMURA_REVISION_PACKET_PATH:-}""#,
    );

    let output = run_ok(&repo_root, &["task", "work", "2"]);
    let packet = output
        .lines()
        .find_map(|line| line.strip_prefix("REVISION_PACKET="))
        .expect("missing REVISION_PACKET line");
    assert!(
        Path::new(packet).exists(),
        "missing revision packet in work context:\n{output}"
    );
    let contents = std::fs::read_to_string(packet).expect("read revision packet");
    assert!(contents.contains("Task revision packet: 2"));
    assert!(contents.contains("- failed: check"));
}

// @verifies TASK_LAUNCH.WORK.EXPORTS_RESOLVED_TASK_ENVIRONMENT_POLICY_WHEN_PRESENT
#[test]
fn task_work_exports_resolved_task_environment_policy_when_present() {
    let repo_root = unique_temp_dir("task-work-environment-policy");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "custom", "work", "--root"]);
    let config_path = repo_root.join("kimura.toml");
    let config = std::fs::read_to_string(&config_path).expect("read config");
    let rewritten = format!(
        "{config}\n[task_environments.same-machine-work]\ncapability_classes = [\"task-metadata\", \"task-topology\", \"task-runtime\", \"repo-vcs-runtime\", \"host-toolchain\"]\nread_only_paths = [\"/tmp/kimura-side-read\"]\nwritable_paths = [\"/tmp/kimura-side-write\"]\n"
    );
    std::fs::write(&config_path, rewritten).expect("write config");
    set_task_launch_environment_policy(&repo_root, "2", "work", "same-machine-work");
    set_task_launch_command(
        &repo_root,
        "2",
        "work",
        r#"printf 'POLICY=%s\n' "${KIMURA_TASK_ENVIRONMENT_POLICY:-}"; printf 'CAPS=%s\n' "${KIMURA_TASK_ENVIRONMENT_CAPABILITY_CLASSES:-}"; printf 'READ_ONLY=%s\n' "${KIMURA_TASK_ENVIRONMENT_READ_ONLY_PATHS:-}"; printf 'WRITABLE=%s\n' "${KIMURA_TASK_ENVIRONMENT_WRITABLE_PATHS:-}""#,
    );

    let output = run_ok(&repo_root, &["task", "work", "2"]);
    assert_eq!(output_value(&output, "POLICY"), "same-machine-work");
    assert_eq!(
        output_value(&output, "CAPS"),
        "task-metadata,task-topology,task-runtime,repo-vcs-runtime,host-toolchain"
    );
    assert_eq!(
        normalized_path_string(Path::new(&output_value(&output, "READ_ONLY"))),
        normalized_path_string(Path::new("/tmp/kimura-side-read"))
    );
    assert_eq!(
        normalized_path_string(Path::new(&output_value(&output, "WRITABLE"))),
        normalized_path_string(Path::new("/tmp/kimura-side-write"))
    );
}

// @verifies TASK_LAUNCH.CONFIG.UNKNOWN_TASK_ENVIRONMENT_POLICY_REFERENCE_FAILS_WORK_LAUNCH
#[test]
fn task_work_rejects_unknown_task_environment_policy_reference() {
    let repo_root = unique_temp_dir("task-work-unknown-environment-policy");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "custom", "work", "--root"]);
    set_task_launch_environment_policy(&repo_root, "2", "work", "missing-policy");
    set_task_launch_command(&repo_root, "2", "work", r#"printf 'UNUSED=1\n'"#);

    let output = run_err(&repo_root, &["task", "work", "2"]);
    assert!(output.contains("unknown task environment policy `missing-policy`"));
    assert!(output.contains("task 2 work launch"));
}

// @verifies TASK_LAUNCH.COMMANDS.CUSTOM_REVIEW_COMMAND_RUNS_IN_TASK_CONTEXT
#[test]
fn custom_review_command_runs_in_task_context() {
    let repo_root = unique_temp_dir("task-review-command");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "custom", "review", "--root"],
    );
    set_task_launch_command(
        &repo_root,
        "2",
        "review",
        r#"printf 'PWD=%s\n' "$(pwd -P)"; printf 'WORKSPACE=%s\n' "${KIMURA_WORKSPACE_NAME:-}"; printf 'SESSION_ID=%s\n' "${KIMURA_SESSION_ID:-}"; printf 'PACKET=%s\n' "${KIMURA_REVIEW_PACKET_PATH:-}"; printf 'DIFF=%s\n' "${KIMURA_REVIEW_DIFF_PATH:-}""#,
    );
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["task", "pause", "2"]);
    let expected_workspace_root = managed_workspace_path(&repo_root, "2");

    let output = run_ok(&repo_root, &["task", "review", "2"]);
    assert!(output.contains("PWD="));
    assert!(output.contains("WORKSPACE=task-2"));
    assert!(output.contains("Task review: 2 using custom command in workspace task-2"));
    let packet = output
        .lines()
        .find_map(|line| line.strip_prefix("PACKET="))
        .expect("missing PACKET line");
    let diff = output
        .lines()
        .find_map(|line| line.strip_prefix("DIFF="))
        .expect("missing DIFF line");
    assert!(
        Path::new(packet).exists(),
        "missing review packet:\n{output}"
    );
    assert!(Path::new(diff).exists(), "missing review diff:\n{output}");
    assert!(std::fs::read_to_string(packet)
        .expect("read review packet")
        .contains("Task review packet: 2"));
    assert_eq!(
        normalized_path_string(Path::new(
            output
                .lines()
                .find_map(|line| line.strip_prefix("PWD="))
                .expect("missing PWD line")
        )),
        normalized_path_string(&expected_workspace_root)
    );
}

// @verifies TASK_LAUNCH.CONFIG.REVIEW_SUPPORTS_PRESET_OR_COMMAND
#[test]
fn task_review_config_supports_preset_or_command() {
    let repo_root = unique_temp_dir("task-review-config-supports-preset-or-command");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "custom", "review", "--root"],
    );
    set_task_launch_command(&repo_root, "2", "review", r#"printf 'KIND=command\n'"#);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["task", "pause", "2"]);

    run_ok(&repo_root, &["task", "create", "shell", "review", "--root"]);
    set_task_launch_config(&repo_root, "3", "review", "shell");
    run_ok(&repo_root, &["task", "start", "3"]);
    run_ok(&repo_root, &["task", "pause", "3"]);
    let shell_script = repo_root.join("fake-shell-review-kind.sh");
    write_executable_script(&shell_script, "#!/bin/sh\nprintf 'KIND=preset\\n'\n");

    let command_output = run_ok(&repo_root, &["task", "review", "2"]);
    let preset_output = run_ok_with_owned_env(
        &repo_root,
        &["task", "review", "3"],
        &[("SHELL".to_string(), shell_script.display().to_string())],
    );

    assert!(command_output.contains("KIND=command"));
    assert!(stdout(&preset_output).contains("KIND=preset"));
}

fn run_review_with_work_wire_audit() -> (std::path::PathBuf, String) {
    let repo_root = unique_temp_dir("task-review-work-wire-audit");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "custom", "review", "--root"],
    );
    set_task_launch_command(
        &repo_root,
        "2",
        "review",
        r#"printf 'AUDIT=%s\n' "${KIMURA_WORK_WIRE_AUDIT_PATH:-}"; printf 'PACKET=%s\n' "${KIMURA_REVIEW_PACKET_PATH:-}""#,
    );
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["task", "pause", "2"]);
    let audit_path = repo_root
        .join(".kimura")
        .join("work")
        .join("2")
        .join("wire-audit.jsonl");
    std::fs::create_dir_all(audit_path.parent().expect("audit parent")).expect("create audit dir");
    std::fs::write(
        &audit_path,
        "{\"direction\":\"outbound\",\"message\":{\"method\":\"tool/call\"}}\n",
    )
    .expect("write audit");

    let output = run_ok(&repo_root, &["task", "review", "2"]);
    (audit_path, output)
}

// @verifies TASK_LAUNCH.REVIEW.EXPORTS_WORK_WIRE_AUDIT_WHEN_PRESENT
#[test]
fn task_review_exports_work_wire_audit_when_present() {
    let (audit_path, output) = run_review_with_work_wire_audit();
    let exported_audit = output
        .lines()
        .find_map(|line| line.strip_prefix("AUDIT="))
        .expect("missing AUDIT line");
    assert_eq!(
        normalized_path_string(Path::new(exported_audit)),
        normalized_path_string(&audit_path)
    );
}

// @verifies TASK_LAUNCH.REVIEW.EXPORTS_RESOLVED_TASK_ENVIRONMENT_POLICY_WHEN_PRESENT
#[test]
fn task_review_exports_resolved_task_environment_policy_when_present() {
    let repo_root = unique_temp_dir("task-review-environment-policy");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "custom", "review", "--root"],
    );
    let config_path = repo_root.join("kimura.toml");
    let config = std::fs::read_to_string(&config_path).expect("read config");
    let rewritten = format!(
        "{config}\n[task_environments.privileged-review]\ncapability_classes = [\"task-metadata\", \"task-runtime\", \"review-artifacts\", \"review-signing\"]\nread_only_paths = [\"/tmp/kimura-side-read\"]\nwritable_paths = [\"/tmp/kimura-side-write\"]\n"
    );
    std::fs::write(&config_path, rewritten).expect("write config");
    set_task_launch_environment_policy(&repo_root, "2", "review", "privileged-review");
    set_task_launch_command(
        &repo_root,
        "2",
        "review",
        r#"printf 'POLICY=%s\n' "${KIMURA_TASK_ENVIRONMENT_POLICY:-}"; printf 'CAPS=%s\n' "${KIMURA_TASK_ENVIRONMENT_CAPABILITY_CLASSES:-}"; printf 'READ_ONLY=%s\n' "${KIMURA_TASK_ENVIRONMENT_READ_ONLY_PATHS:-}"; printf 'WRITABLE=%s\n' "${KIMURA_TASK_ENVIRONMENT_WRITABLE_PATHS:-}""#,
    );
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["task", "pause", "2"]);

    let output = run_ok(&repo_root, &["task", "review", "2"]);
    assert_eq!(output_value(&output, "POLICY"), "privileged-review");
    assert_eq!(
        output_value(&output, "CAPS"),
        "task-metadata,task-runtime,review-artifacts,review-signing"
    );
    assert_eq!(
        normalized_path_string(Path::new(&output_value(&output, "READ_ONLY"))),
        normalized_path_string(Path::new("/tmp/kimura-side-read"))
    );
    assert_eq!(
        normalized_path_string(Path::new(&output_value(&output, "WRITABLE"))),
        normalized_path_string(Path::new("/tmp/kimura-side-write"))
    );
}

// @verifies TASK_LAUNCH.REVIEW.REVIEW_PACKET_REFERENCES_WORK_WIRE_AUDIT_WHEN_PRESENT
#[test]
fn task_review_packet_references_work_wire_audit_when_present() {
    let (audit_path, output) = run_review_with_work_wire_audit();
    let packet = output
        .lines()
        .find_map(|line| line.strip_prefix("PACKET="))
        .expect("missing PACKET line");
    let packet_contents = std::fs::read_to_string(packet).expect("read review packet");
    assert!(packet_contents.contains("Work wire audit:"));
    assert!(packet_contents.contains(&audit_path.display().to_string()));
    assert!(packet_contents.contains("canonical process-evidence trail"));
}

// @verifies TASK_LAUNCH.PRESETS.EDITOR.OPENS_TASK_CONTEXT_EDITOR
#[test]
fn editor_preset_spawns_editor_in_task_work_context() {
    let repo_root = unique_temp_dir("task-work-editor");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "editor", "work", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "editor");
    let expected_workspace_root = managed_workspace_path(&repo_root, "2");

    let editor_script = repo_root.join("fake-editor-work.sh");
    write_executable_script(
        &editor_script,
        r#"#!/bin/sh
printf 'PWD=%s\n' "$(pwd -P)"
printf 'ARG1=%s\n' "${1:-}"
printf 'WORKSPACE=%s\n' "${KIMURA_WORKSPACE_NAME:-}"
printf 'SESSION_ID=%s\n' "${KIMURA_SESSION_ID:-}"
printf 'PACKET=%s\n' "${KIMURA_REVIEW_PACKET_PATH:-}"
printf 'DIFF=%s\n' "${KIMURA_REVIEW_DIFF_PATH:-}"
"#,
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[("VISUAL".to_string(), editor_script.display().to_string())],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Task work: 2 using preset editor in workspace task-2"));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&expected_workspace_root)
    );
    assert_eq!(
        normalized_stdout_path(&output, "ARG1"),
        normalized_path_string(&expected_workspace_root)
    );
    assert_eq!(stdout_value(&output, "WORKSPACE"), "task-2");
    assert_eq!(stdout_value(&output, "PACKET"), "");
    assert_eq!(stdout_value(&output, "DIFF"), "");
    assert_eq!(
        stdout_value(&output, "SESSION_ID"),
        session_id_for_workspace(&expected_workspace_root).expect("expected active session id")
    );
}

// @verifies TASK_LAUNCH.PRESETS.EDITOR.OPENS_TASK_CONTEXT_EDITOR
#[test]
fn editor_preset_spawns_editor_in_task_review_context() {
    let repo_root = unique_temp_dir("task-review-editor");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "editor", "review", "--root"],
    );
    set_task_launch_config(&repo_root, "2", "review", "editor");
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["task", "pause", "2"]);
    let expected_workspace_root = managed_workspace_path(&repo_root, "2");

    let editor_script = repo_root.join("fake-editor-review.sh");
    write_executable_script(
        &editor_script,
        r#"#!/bin/sh
printf 'PWD=%s\n' "$(pwd -P)"
printf 'ARG1=%s\n' "${1:-}"
printf 'WORKSPACE=%s\n' "${KIMURA_WORKSPACE_NAME:-}"
printf 'SESSION_ID=%s\n' "${KIMURA_SESSION_ID:-}"
printf 'PACKET=%s\n' "${KIMURA_REVIEW_PACKET_PATH:-}"
printf 'DIFF=%s\n' "${KIMURA_REVIEW_DIFF_PATH:-}"
"#,
    );
    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "review", "2"],
        &[("VISUAL".to_string(), editor_script.display().to_string())],
    );

    assert!(output.status.success(), "{}", combined_output(&output));
    assert!(stderr(&output).contains("Task review: 2 using preset editor in workspace task-2"));
    assert_eq!(
        normalized_stdout_path(&output, "PWD"),
        normalized_path_string(&expected_workspace_root)
    );
    let packet_path = stdout_value(&output, "PACKET");
    let diff_path = stdout_value(&output, "DIFF");
    assert!(Path::new(&packet_path).exists());
    assert!(Path::new(&diff_path).exists());
    assert_eq!(
        normalized_stdout_path(&output, "ARG1"),
        normalized_path_string(Path::new(&packet_path))
    );
    assert_eq!(stdout_value(&output, "WORKSPACE"), "task-2");
    assert_eq!(
        stdout_value(&output, "SESSION_ID"),
        session_id_for_workspace(&expected_workspace_root).expect("expected active session id")
    );
}
