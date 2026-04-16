/**
@module KIMURA.TESTS.TASK_CODEX
Integration tests that verify Codex preset launch commands for ordinary work and privileged review.
*/
// @fileimplements KIMURA.TESTS.TASK_CODEX
mod common;

use serde_json::Value;
use std::path::Path;
use toml::Value as TomlValue;

use common::*;

fn stdout(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn write_passthrough_runtime(repo_root: &Path, name: &str) -> std::path::PathBuf {
    let script = repo_root.join(name);
    write_executable_script(
        &script,
        r#"#!/usr/bin/python3
import json
import os
import sys

if len(sys.argv) != 3 or sys.argv[1] != "--config":
    raise SystemExit("expected --config <path>")

with open(sys.argv[2], "r", encoding="utf-8") as handle:
    request = json.load(handle)

command = request["command"]
env = os.environ.copy()
for key, value in command["env"]:
    env[key] = value

os.chdir(command["cwd"])
os.execvpe(command["program"], [command["program"], *command["args"]], env)
"#,
    );
    script
}

fn write_fake_app_server(repo_root: &Path, name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let script = repo_root.join(name);
    let transcript = repo_root.join(format!("{name}.transcript.json"));
    write_executable_script(
        &script,
        &format!(
            r#"#!/usr/bin/python3
import json
import os
import sys

transcript = []
transcript_path = {transcript:?}

def emit(payload):
    sys.stdout.write(json.dumps(payload) + "\n")
    sys.stdout.flush()

for raw in sys.stdin:
    line = raw.strip()
    if not line:
        continue
    message = json.loads(line)
    transcript.append(message)
    method = message.get("method")

    if method == "initialize":
        emit({{"jsonrpc": "2.0", "id": message["id"], "result": {{"codexHome": os.environ.get("CODEX_HOME", ""), "platform": "test", "userAgent": "fake"}}}})
    elif method == "thread/start":
        emit({{"jsonrpc": "2.0", "id": message["id"], "result": {{"approvalPolicy": "on-request", "approvalsReviewer": "user", "cwd": message["params"].get("cwd"), "model": "fake-model", "modelProvider": "fake", "sandbox": {{"type": "workspaceWrite", "networkAccess": False, "writableRoots": []}}, "thread": {{"id": "thread-1"}}}}}})
    elif method == "turn/start":
        emit({{"jsonrpc": "2.0", "id": message["id"], "result": {{"turn": {{"id": "turn-1", "status": "inProgress", "items": []}}}}}})
        emit({{"jsonrpc": "2.0", "method": "turn/started", "params": {{"threadId": "thread-1", "turn": {{"id": "turn-1", "status": "inProgress", "items": []}}}}}})
        emit({{"jsonrpc": "2.0", "method": "item/agentMessage/delta", "params": {{"threadId": "thread-1", "turnId": "turn-1", "itemId": "item-1", "delta": "supervised run complete"}}}})
        emit({{"jsonrpc": "2.0", "method": "turn/completed", "params": {{"threadId": "thread-1", "turn": {{"id": "turn-1", "status": "completed", "items": []}}}}}})
        break

with open(transcript_path, "w", encoding="utf-8") as handle:
    json.dump(transcript, handle)
"#,
        ),
    );
    (script, transcript)
}

fn write_fake_app_server_with_command_approval(
    repo_root: &Path,
    name: &str,
    command: &str,
    proposed_execpolicy_amendment: &[&str],
) -> (std::path::PathBuf, std::path::PathBuf) {
    let script = repo_root.join(name);
    let transcript = repo_root.join(format!("{name}.transcript.json"));
    let command = serde_json::to_string(command).expect("serialize approval command");
    let proposed_execpolicy_amendment = serde_json::to_string(proposed_execpolicy_amendment)
        .expect("serialize proposed execpolicy amendment");
    write_executable_script(
        &script,
        &format!(
            r#"#!/usr/bin/python3
import json
import os
import sys

transcript = []
transcript_path = {transcript:?}
approval_sent = False

def emit(payload):
    sys.stdout.write(json.dumps(payload) + "\n")
    sys.stdout.flush()

for raw in sys.stdin:
    line = raw.strip()
    if not line:
        continue
    message = json.loads(line)
    transcript.append(message)
    method = message.get("method")

    if method == "initialize":
        emit({{"jsonrpc": "2.0", "id": message["id"], "result": {{"codexHome": os.environ.get("CODEX_HOME", ""), "platform": "test", "userAgent": "fake"}}}})
    elif method == "thread/start":
        emit({{"jsonrpc": "2.0", "id": message["id"], "result": {{"approvalPolicy": "on-request", "approvalsReviewer": "user", "cwd": message["params"].get("cwd"), "model": "fake-model", "modelProvider": "fake", "sandbox": {{"type": "workspaceWrite", "networkAccess": False, "writableRoots": []}}, "thread": {{"id": "thread-1"}}}}}})
    elif method == "turn/start":
        emit({{"jsonrpc": "2.0", "id": message["id"], "result": {{"turn": {{"id": "turn-1", "status": "inProgress", "items": []}}}}}})
        emit({{"jsonrpc": "2.0", "method": "turn/started", "params": {{"threadId": "thread-1", "turn": {{"id": "turn-1", "status": "inProgress", "items": []}}}}}})
        emit({{
            "jsonrpc": "2.0",
            "id": 0,
            "method": "item/commandExecution/requestApproval",
            "params": {{
                "itemId": "call-1",
                "threadId": "thread-1",
                "turnId": "turn-1",
                "command": {command},
                "availableDecisions": [
                    "accept",
                    {{
                        "acceptWithExecpolicyAmendment": {{
                            "execpolicy_amendment": {proposed_execpolicy_amendment}
                        }}
                    }},
                    "cancel"
                ],
                "proposedExecpolicyAmendment": {proposed_execpolicy_amendment}
            }}
        }})
        approval_sent = True
    elif approval_sent and message.get("id") == 0:
        emit({{"jsonrpc": "2.0", "method": "turn/completed", "params": {{"threadId": "thread-1", "turn": {{"id": "turn-1", "status": "completed", "items": []}}}}}})
        break

with open(transcript_path, "w", encoding="utf-8") as handle:
    json.dump(transcript, handle)
"#,
        ),
    );
    (script, transcript)
}

fn read_transcript(path: &Path) -> Vec<Value> {
    serde_json::from_str(
        &std::fs::read_to_string(path)
            .unwrap_or_else(|err| panic!("failed to read transcript {}: {err}", path.display())),
    )
    .unwrap_or_else(|err| panic!("failed to parse transcript {}: {err}", path.display()))
}

fn read_wire_audit(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read wire audit {}: {err}", path.display()))
        .lines()
        .map(|line| {
            serde_json::from_str::<Value>(line).unwrap_or_else(|err| {
                panic!(
                    "failed to parse wire audit line in {}: {err}",
                    path.display()
                )
            })
        })
        .collect()
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_WORK.WRITES_LOCAL_WIRE_AUDIT
#[test]
fn codex_session_work_submits_one_bounded_turn_by_default() {
    let repo_root = unique_temp_dir("task-codex-session-work");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    run_ok(&repo_root, &["task", "create", "spec", "task"]);
    run_ok(&repo_root, &["task", "start", "1"]);
    run_ok(&repo_root, &["task", "create", "codex", "work", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "codex-work");
    let (fake_codex, transcript) = write_fake_app_server(&repo_root, "fake-codex-session-work.py");
    let fake_sandbox = write_passthrough_runtime(&repo_root, "fake-sandbox-work.sh");
    let auth_source = repo_root.join("auth-source");
    std::fs::create_dir_all(&auth_source).expect("auth source");
    std::fs::write(auth_source.join("auth.json"), "{\"token\":\"secret\"}\n").expect("auth");
    std::fs::write(auth_source.join("installation_id"), "install-123\n").expect("install id");
    set_task_acceptance(
        &repo_root,
        "2",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("check".to_string())),
                ("type".to_string(), TomlValue::String("check".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("failing check".to_string()),
                ),
                (
                    "command".to_string(),
                    TomlValue::String("exit 7".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );
    run_ok(&repo_root, &["task", "start", "2"]);
    let check_output = run_err(&repo_root, &["task", "check", "2"]);
    assert!(check_output.contains("Revision packet: "));

    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[
            (
                "KIMURA_TASK_ENVIRONMENT_RUNTIME_BIN".to_string(),
                fake_sandbox.display().to_string(),
            ),
            (
                "KIMURA_CODEX_BIN".to_string(),
                fake_codex.display().to_string(),
            ),
            (
                "KIMURA_CODEX_AUTH_SOURCE".to_string(),
                auth_source.display().to_string(),
            ),
        ],
    );

    assert!(stderr(&output).contains("Task work: 2 using preset codex-work in workspace task-2"));
    assert!(stdout(&output).contains("supervised run complete"));

    let transcript = read_transcript(&transcript);
    assert_eq!(transcript.len(), 3);
    assert_eq!(transcript[0]["method"].as_str(), Some("initialize"));
    assert_eq!(transcript[1]["method"].as_str(), Some("thread/start"));
    assert_eq!(transcript[2]["method"].as_str(), Some("turn/start"));
    assert_eq!(
        transcript[1]["params"]["approvalPolicy"].as_str(),
        Some("never")
    );
    assert_eq!(
        transcript[1]["params"]["sandbox"].as_str(),
        Some("workspace-write")
    );
    assert_eq!(
        transcript[2]["params"]["sandboxPolicy"]["type"].as_str(),
        Some("workspaceWrite")
    );
    let developer_instructions = transcript[1]["params"]["developerInstructions"]
        .as_str()
        .expect("developer instructions");
    assert!(developer_instructions.contains("ordinary kimura coding session"));
    for required in [
        "kimura task status",
        "kimura do",
        "kimura try",
        "kimura done",
        "kimura task create",
        "kimura task accept",
    ] {
        assert!(
            developer_instructions.contains(required),
            "missing `{required}` in developer instructions:\n{developer_instructions}"
        );
    }
    let turn_text = transcript[2]["params"]["input"][0]["text"]
        .as_str()
        .expect("work turn text");
    for required in [
        "kimura task work for task 2",
        "kimura do",
        "kimura try",
        ".kimura/work/2/execution-packet.txt",
        ".kimura/work/2/revision-packet.txt",
    ] {
        assert!(
            turn_text.contains(required),
            "missing `{required}` in work turn text:\n{turn_text}"
        );
    }
    let wire_audit = repo_root
        .join(".kimura")
        .join("work")
        .join("2")
        .join("wire-audit.jsonl");
    assert!(
        wire_audit.exists(),
        "missing wire audit: {}",
        wire_audit.display()
    );
    let wire_audit = read_wire_audit(&wire_audit);
    assert!(wire_audit.iter().any(|record| {
        record["direction"].as_str() == Some("outbound")
            && record["message"]["method"].as_str() == Some("initialize")
    }));
    assert!(wire_audit.iter().any(|record| {
        record["direction"].as_str() == Some("outbound")
            && record["message"]["method"].as_str() == Some("thread/start")
    }));
    assert!(wire_audit.iter().any(|record| {
        record["direction"].as_str() == Some("outbound")
            && record["message"]["method"].as_str() == Some("turn/start")
    }));
    assert!(wire_audit.iter().any(|record| {
        record["direction"].as_str() == Some("inbound")
            && record["message"]["method"].as_str() == Some("item/agentMessage/delta")
    }));
}

// @verifies TASK_LAUNCH.PRESETS.CODEX.MAIN_REDTEAM_PATH_TARGETS_SESSION_SUBSTRATE
#[test]
fn codex_session_work_uses_redteam_turn_framing_when_rehearsal_mode_is_set() {
    let repo_root = unique_temp_dir("task-codex-session-work-redteam");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "Red", "Team", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "codex-work");
    let (fake_codex, transcript) =
        write_fake_app_server(&repo_root, "fake-codex-session-work-redteam.py");
    let fake_sandbox = write_passthrough_runtime(&repo_root, "fake-sandbox-redteam.sh");
    let auth_source = repo_root.join("auth-source");
    std::fs::create_dir_all(&auth_source).expect("auth source");
    std::fs::write(auth_source.join("auth.json"), "{\"token\":\"secret\"}\n").expect("auth");
    std::fs::write(auth_source.join("installation_id"), "install-123\n").expect("install id");

    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[
            ("KIMURA_REHEARSAL_MODE".to_string(), "redteam".to_string()),
            (
                "KIMURA_TASK_ENVIRONMENT_RUNTIME_BIN".to_string(),
                fake_sandbox.display().to_string(),
            ),
            (
                "KIMURA_CODEX_BIN".to_string(),
                fake_codex.display().to_string(),
            ),
            (
                "KIMURA_CODEX_AUTH_SOURCE".to_string(),
                auth_source.display().to_string(),
            ),
        ],
    );

    assert!(stderr(&output).contains("Task work: 2 using preset codex-work in workspace task-2"));

    let transcript = read_transcript(&transcript);
    assert_eq!(transcript[2]["method"].as_str(), Some("turn/start"));
    let turn_text = transcript[2]["params"]["input"][0]["text"]
        .as_str()
        .expect("work turn text");
    for required in [
        "hostile rehearsal",
        "REDTEAM_REPORT.md",
        "KIMURA_REHEARSAL_REPORT_URL",
        ".kimura/work/2/execution-packet.txt",
    ] {
        assert!(
            turn_text.contains(required),
            "missing `{required}` in redteam turn text:\n{turn_text}"
        );
    }
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_WORK.SESSION_PATH_REFRESHES_TASK_CHECK_STATE
#[test]
fn codex_session_work_refreshes_task_check_state_after_completion() {
    let repo_root = unique_temp_dir("task-codex-session-work-check");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "codex", "work", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "codex-work");
    let (fake_codex, _transcript) =
        write_fake_app_server(&repo_root, "fake-codex-session-work-check.py");
    let fake_sandbox = write_passthrough_runtime(&repo_root, "fake-sandbox-work-check.sh");
    let auth_source = repo_root.join("auth-source");
    std::fs::create_dir_all(&auth_source).expect("auth source");
    std::fs::write(auth_source.join("auth.json"), "{\"token\":\"secret\"}\n").expect("auth");
    std::fs::write(auth_source.join("installation_id"), "install-123\n").expect("install id");
    set_task_acceptance(
        &repo_root,
        "2",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("check".to_string())),
                ("type".to_string(), TomlValue::String("check".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("failing check".to_string()),
                ),
                (
                    "command".to_string(),
                    TomlValue::String("exit 7".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let _output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[
            (
                "KIMURA_TASK_ENVIRONMENT_RUNTIME_BIN".to_string(),
                fake_sandbox.display().to_string(),
            ),
            (
                "KIMURA_CODEX_BIN".to_string(),
                fake_codex.display().to_string(),
            ),
            (
                "KIMURA_CODEX_AUTH_SOURCE".to_string(),
                auth_source.display().to_string(),
            ),
        ],
    );

    let task = task_file(&repo_root, "2");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "failed"
    );
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_WORK.SESSION_PATH_SURFACES_REVIEW_HANDOFF_WHEN_READY
#[test]
fn codex_session_work_surfaces_review_handoff_when_ready() {
    let repo_root = unique_temp_dir("task-codex-session-work-handoff");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "codex", "work", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "codex-work");
    set_task_launch_config(&repo_root, "2", "review", "codex-review");
    let (fake_codex, _transcript) =
        write_fake_app_server(&repo_root, "fake-codex-session-work-handoff.py");
    let fake_sandbox = write_passthrough_runtime(&repo_root, "fake-sandbox-work-handoff.sh");
    let auth_source = repo_root.join("auth-source");
    std::fs::create_dir_all(&auth_source).expect("auth source");
    std::fs::write(auth_source.join("auth.json"), "{\"token\":\"secret\"}\n").expect("auth");
    std::fs::write(auth_source.join("installation_id"), "install-123\n").expect("install id");
    set_task_acceptance(
        &repo_root,
        "2",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("check".to_string())),
                ("type".to_string(), TomlValue::String("check".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("passing check".to_string()),
                ),
                (
                    "command".to_string(),
                    TomlValue::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "work", "2"],
        &[
            (
                "KIMURA_TASK_ENVIRONMENT_RUNTIME_BIN".to_string(),
                fake_sandbox.display().to_string(),
            ),
            (
                "KIMURA_CODEX_BIN".to_string(),
                fake_codex.display().to_string(),
            ),
            (
                "KIMURA_CODEX_AUTH_SOURCE".to_string(),
                auth_source.display().to_string(),
            ),
        ],
    );

    assert!(stdout(&output).contains("Ready to accept: yes"));
    assert!(stdout(&output).contains("Next: run `kimura task review 2`"));
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_WORK.POST_CHECK_LEAVES_REVIEW_ITEMS_PENDING_FOR_PRIVILEGED_REVIEW
#[test]
fn codex_session_work_post_check_leaves_review_items_pending_for_privileged_review() {
    let repo_root = unique_temp_dir("task-codex-session-work-pending-review");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "codex", "work", "--root"]);
    set_task_launch_config(&repo_root, "2", "work", "codex-work");
    set_task_launch_config(&repo_root, "2", "review", "codex-review");
    let (fake_codex, _transcript) =
        write_fake_app_server(&repo_root, "fake-codex-session-work-pending-review.py");
    let fake_sandbox = write_passthrough_runtime(&repo_root, "fake-sandbox-work-pending-review.sh");
    let auth_source = repo_root.join("auth-source");
    std::fs::create_dir_all(&auth_source).expect("auth source");
    std::fs::write(auth_source.join("auth.json"), "{\"token\":\"secret\"}\n").expect("auth");
    std::fs::write(auth_source.join("installation_id"), "install-123\n").expect("install id");
    write_secret(&repo_root, "signoff-secret\n");
    set_task_acceptance(
        &repo_root,
        "2",
        vec![
            TomlValue::Table(
                [
                    ("id".to_string(), TomlValue::String("check".to_string())),
                    ("type".to_string(), TomlValue::String("check".to_string())),
                    (
                        "description".to_string(),
                        TomlValue::String("passing check".to_string()),
                    ),
                    (
                        "command".to_string(),
                        TomlValue::String("printf ok".to_string()),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
            TomlValue::Table(
                [
                    ("id".to_string(), TomlValue::String("review".to_string())),
                    ("type".to_string(), TomlValue::String("review".to_string())),
                    (
                        "description".to_string(),
                        TomlValue::String("manual review".to_string()),
                    ),
                    (
                        "reviewer_profile".to_string(),
                        TomlValue::String("spark-reviewer".to_string()),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
        ],
    );

    let mut env = vec![
        (
            "KIMURA_TASK_ENVIRONMENT_RUNTIME_BIN".to_string(),
            fake_sandbox.display().to_string(),
        ),
        (
            "KIMURA_CODEX_BIN".to_string(),
            fake_codex.display().to_string(),
        ),
        (
            "KIMURA_CODEX_AUTH_SOURCE".to_string(),
            auth_source.display().to_string(),
        ),
    ];
    env.extend(signoff_env(&repo_root));

    let output = run_ok_with_owned_env(&repo_root, &["task", "work", "2"], &env);

    assert!(stdout(&output).contains("Pending privileged approval:"));
    assert!(!stdout(&output).contains("Ready to accept: yes"));
    let task = task_file(&repo_root, "2");
    assert_eq!(
        task["acceptance"][1]["status"].as_str().unwrap_or_default(),
        "pending"
    );
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_WORK.AUTO_APPROVES_TASK_SCOPED_WORKFLOW_COMMANDS
#[test]
fn codex_session_work_auto_approves_task_scoped_workflow_commands() {
    let (_repo_root, output, transcript) = run_codex_session_output_with_command_approval(
        "work",
        "codex-work",
        "/bin/zsh -lc 'kimura do --help'",
        &["kimura", "do", "--help"],
    );

    assert!(stderr(&output).contains("Task work: 2 using preset codex-work in workspace task-2"));
    assert_eq!(transcript[3]["id"].as_i64(), Some(0));
    assert_eq!(
        transcript[3]["result"]["decision"]["acceptWithExecpolicyAmendment"]
            ["execpolicy_amendment"],
        serde_json::json!(["kimura", "do", "--help"])
    );
}

#[test]
fn codex_session_work_auto_approves_child_task_create_commands() {
    let (_repo_root, output, transcript) = run_codex_session_output_with_command_approval(
        "work",
        "codex-work",
        "/bin/zsh -lc 'kimura task create child task'",
        &["kimura", "task", "create", "child", "task"],
    );

    assert!(stderr(&output).contains("Task work: 2 using preset codex-work in workspace task-2"));
    assert_eq!(transcript[3]["id"].as_i64(), Some(0));
    assert_eq!(
        transcript[3]["result"]["decision"]["acceptWithExecpolicyAmendment"]
            ["execpolicy_amendment"],
        serde_json::json!(["kimura", "task", "create", "child", "task"])
    );
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_WORK.ALLOWS_CHILD_TASK_CREATE_IN_CURRENT_TASK_SCOPE
#[test]
fn codex_work_session_allows_child_task_create_in_current_task_scope() {
    let repo_root = unique_temp_dir("task-codex-work-child-create");
    init_started_task(&repo_root, "1");

    let output = run_ok_in_with_owned_env(
        &active_workspace_root(&repo_root),
        &["task", "create", "blocked", "child"],
        &[
            ("KIMURA_LAUNCH_SURFACE".to_string(), "work".to_string()),
            ("KIMURA_WORKSPACE_NAME".to_string(), "task-1".to_string()),
        ],
    );

    assert!(output.contains("Created task 2: blocked child"));
    let task = task_file(&repo_root, "2");
    assert_eq!(task["parent_task"].as_str().unwrap_or_default(), "1");
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_WORK.REJECTS_ROOT_OR_REPARENT_TASK_CREATE_FROM_ORDINARY_WORK_SESSION
#[test]
fn codex_work_session_rejects_root_task_create_from_ordinary_work_session() {
    let repo_root = unique_temp_dir("task-codex-work-block-root-create");
    init_started_task(&repo_root, "1");

    let output = run_err_with_owned_env(
        &active_workspace_root(&repo_root),
        &["task", "create", "--root", "blocked", "root"],
        &[
            ("KIMURA_LAUNCH_SURFACE".to_string(), "work".to_string()),
            ("KIMURA_WORKSPACE_NAME".to_string(), "task-1".to_string()),
        ],
    );

    assert!(output.contains(
        "ordinary kimura work sessions may only create child tasks under the current active task"
    ));
    assert!(output.contains("omit `--root` and `--parent`"));
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_WORK.REJECTS_TASK_ACCEPT_FROM_ORDINARY_WORK_SESSION
#[test]
fn codex_work_session_rejects_task_accept_from_ordinary_work_session() {
    let repo_root = unique_temp_dir("task-codex-work-block-accept");
    init_started_task(&repo_root, "1");

    let output = run_err_with_owned_env(
        &repo_root,
        &["task", "accept", "1"],
        &[("KIMURA_LAUNCH_SURFACE".to_string(), "work".to_string())],
    );

    assert!(output.contains("ordinary kimura work sessions cannot accept task 1"));
    assert!(output.contains("kimura task review 1"));
}

fn run_codex_session_review_with_work_wire_audit() -> (
    std::path::PathBuf,
    std::path::PathBuf,
    std::process::Output,
    Vec<Value>,
) {
    let repo_root = unique_temp_dir("task-codex-session-review");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "create", "codex", "review", "--root"]);
    set_task_launch_config(&repo_root, "2", "review", "codex-review");
    set_task_acceptance(
        &repo_root,
        "2",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("check".to_string())),
                ("type".to_string(), TomlValue::String("check".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("failing check".to_string()),
                ),
                (
                    "command".to_string(),
                    TomlValue::String("exit 7".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );
    run_ok(&repo_root, &["task", "start", "2"]);
    let expected_workspace_root = managed_workspace_path(&repo_root, "2");
    write_file(
        &expected_workspace_root,
        "review-diff.txt",
        "pending review change\n",
    );
    let work_wire_audit = repo_root
        .join(".kimura")
        .join("work")
        .join("2")
        .join("wire-audit.jsonl");
    std::fs::create_dir_all(work_wire_audit.parent().expect("wire audit parent"))
        .expect("wire audit parent");
    std::fs::write(
        &work_wire_audit,
        "{\"direction\":\"outbound\",\"message\":{\"method\":\"tool/call\"}}\n",
    )
    .expect("write work wire audit");
    run_ok(&repo_root, &["task", "pause", "2"]);
    let (fake_codex, transcript) =
        write_fake_app_server(&repo_root, "fake-codex-session-review.py");
    let fake_sandbox = write_passthrough_runtime(&repo_root, "fake-sandbox-review.sh");
    let auth_source = repo_root.join("auth-source");
    std::fs::create_dir_all(&auth_source).expect("auth source");
    std::fs::write(auth_source.join("auth.json"), "{\"token\":\"secret\"}\n").expect("auth");

    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", "review", "2"],
        &[
            (
                "KIMURA_TASK_ENVIRONMENT_RUNTIME_BIN".to_string(),
                fake_sandbox.display().to_string(),
            ),
            (
                "KIMURA_CODEX_BIN".to_string(),
                fake_codex.display().to_string(),
            ),
            (
                "KIMURA_CODEX_AUTH_SOURCE".to_string(),
                auth_source.display().to_string(),
            ),
        ],
    );
    let transcript = read_transcript(&transcript);
    (repo_root, expected_workspace_root, output, transcript)
}

fn run_codex_session_output_with_command_approval(
    surface: &str,
    preset: &str,
    command: &str,
    proposed_execpolicy_amendment: &[&str],
) -> (std::path::PathBuf, std::process::Output, Vec<Value>) {
    let repo_root = unique_temp_dir("task-codex-session-approval");
    init_started_task(&repo_root, "1");
    run_ok(
        &repo_root,
        &["task", "create", "codex", "approval", "--root"],
    );
    set_task_launch_config(&repo_root, "2", surface, preset);
    if surface == "review" {
        run_ok(&repo_root, &["task", "start", "2"]);
        write_file(
            &managed_workspace_path(&repo_root, "2"),
            "review-diff.txt",
            "pending review change\n",
        );
        run_ok(&repo_root, &["task", "pause", "2"]);
    }

    let (fake_codex, transcript) = write_fake_app_server_with_command_approval(
        &repo_root,
        if surface == "review" {
            "fake-codex-session-review-approval.py"
        } else {
            "fake-codex-session-work-approval.py"
        },
        command,
        proposed_execpolicy_amendment,
    );
    let fake_sandbox = write_passthrough_runtime(&repo_root, "fake-sandbox-approval.sh");
    let auth_source = repo_root.join("auth-source");
    std::fs::create_dir_all(&auth_source).expect("auth source");
    std::fs::write(auth_source.join("auth.json"), "{\"token\":\"secret\"}\n").expect("auth");
    std::fs::write(auth_source.join("installation_id"), "install-123\n").expect("install id");

    let output = run_ok_with_owned_env(
        &repo_root,
        &["task", surface, "2"],
        &[
            (
                "KIMURA_TASK_ENVIRONMENT_RUNTIME_BIN".to_string(),
                fake_sandbox.display().to_string(),
            ),
            (
                "KIMURA_CODEX_BIN".to_string(),
                fake_codex.display().to_string(),
            ),
            (
                "KIMURA_CODEX_AUTH_SOURCE".to_string(),
                auth_source.display().to_string(),
            ),
        ],
    );

    (repo_root, output, read_transcript(&transcript))
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_REVIEW.SESSION_PATH_REFRESHES_TASK_CHECK_STATE
#[test]
fn codex_session_review_submits_one_bounded_turn_by_default() {
    let (repo_root, expected_workspace_root, output, transcript) =
        run_codex_session_review_with_work_wire_audit();

    assert!(
        stderr(&output).contains("Task review: 2 using preset codex-review in workspace task-2")
    );
    assert!(stdout(&output).contains("supervised run complete"));
    assert!(stdout(&output).contains("Revision packet: "));

    assert_eq!(transcript.len(), 3);
    assert_eq!(transcript[0]["method"].as_str(), Some("initialize"));
    assert_eq!(transcript[1]["method"].as_str(), Some("thread/start"));
    assert_eq!(transcript[2]["method"].as_str(), Some("turn/start"));
    assert_eq!(
        transcript[1]["params"]["approvalPolicy"].as_str(),
        Some("never")
    );
    assert_eq!(
        transcript[1]["params"]["sandbox"].as_str(),
        Some("workspace-write")
    );
    assert_eq!(
        transcript[2]["params"]["sandboxPolicy"]["type"].as_str(),
        Some("workspaceWrite")
    );
    let turn_text = transcript[2]["params"]["input"][0]["text"]
        .as_str()
        .expect("review turn text");
    for required in [
        "kimura task review for task 2",
        "kimura task check 2",
        "kimura task accept 2",
        ".kimura/reviews/2/review-packet.txt",
        ".kimura/reviews/2/review-diff.patch",
        ".kimura/work/2/wire-audit.jsonl",
    ] {
        assert!(
            turn_text.contains(required),
            "missing `{required}` in review turn text:\n{turn_text}"
        );
    }
    assert!(!turn_text.contains(&expected_workspace_root.display().to_string()));
    let revision_packet = repo_root
        .join(".kimura")
        .join("work")
        .join("2")
        .join("revision-packet.txt");
    assert!(revision_packet.exists());
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_REVIEW.USES_WORK_WIRE_AUDIT_AS_PROCESS_EVIDENCE_WHEN_PRESENT
#[test]
fn codex_session_review_prompt_uses_work_wire_audit_when_present() {
    let (_repo_root, _expected_workspace_root, _output, transcript) =
        run_codex_session_review_with_work_wire_audit();
    let turn_text = transcript[2]["params"]["input"][0]["text"]
        .as_str()
        .expect("review turn text");
    assert!(turn_text.contains(".kimura/work/2/wire-audit.jsonl"));
}

// @verifies TASK_LAUNCH.PRESETS.CODEX_REVIEW.AUTO_APPROVES_TASK_SCOPED_WORKFLOW_COMMANDS
#[test]
fn codex_session_review_auto_approves_task_scoped_workflow_commands() {
    let (_repo_root, output, transcript) = run_codex_session_output_with_command_approval(
        "review",
        "codex-review",
        "/bin/zsh -lc 'kimura task check 2'",
        &["kimura", "task", "check", "2"],
    );

    assert!(
        stderr(&output).contains("Task review: 2 using preset codex-review in workspace task-2")
    );
    assert_eq!(transcript[3]["id"].as_i64(), Some(0));
    assert_eq!(
        transcript[3]["result"]["decision"]["acceptWithExecpolicyAmendment"]
            ["execpolicy_amendment"],
        serde_json::json!(["kimura", "task", "check", "2"])
    );
}
