/**
@module KIMURA.TESTS.RECOVERY
Integration tests that verify recovery-key validation and forced pause/cancel behavior for stranded tasks.
*/
// @fileimplements KIMURA.TESTS.RECOVERY
mod common;

use std::fs;

use common::*;

fn strand_active_task(repo_root: &std::path::Path) {
    let sessions_dir = session_credentials_dir(repo_root);
    if sessions_dir.exists() {
        fs::remove_dir_all(&sessions_dir).unwrap_or_else(|err| {
            panic!(
                "failed to remove session credentials {}: {err}",
                sessions_dir.display()
            )
        });
    }
    let current_dir = current_session_dir(repo_root);
    if current_dir.exists() {
        fs::remove_dir_all(&current_dir).unwrap_or_else(|err| {
            panic!(
                "failed to remove current session state {}: {err}",
                current_dir.display()
            )
        });
    }
}

fn write_recovery_key(repo_root: &std::path::Path, bytes: &[u8]) {
    let path = recovery_key_path(repo_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|err| {
            panic!(
                "failed to create recovery key dir {}: {err}",
                parent.display()
            )
        });
    }
    fs::write(&path, bytes)
        .unwrap_or_else(|err| panic!("failed to write recovery key {}: {err}", path.display()));
}

fn newest_recovery_artifact(repo_root: &std::path::Path) -> JsonValue {
    let mut entries = fs::read_dir(recovery_artifacts_dir(repo_root))
        .expect("recovery artifacts dir should exist")
        .flatten()
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    entries.sort();
    let path = entries
        .pop()
        .expect("expected at least one recovery artifact");
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read recovery artifact {}: {err}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|err| {
        panic!(
            "failed to parse recovery artifact {}: {err}",
            path.display()
        )
    })
}

// @verifies TASK_WORKSPACE.AUTHORITY_RECOVERY.MISSING_STDIN_KEY_GUIDES_TO_RESOLVED_XDG_KEY_PATH
#[test]
fn forced_task_operations_without_stdin_key_render_exact_resolved_recovery_key_path() {
    let repo_root = unique_temp_dir("recovery-guidance");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "left", "open"]);

    let output = run_err_with_input(&repo_root, &["task", "pause", "1", "--force"], b"");
    let key_path = recovery_key_path(&repo_root);
    assert!(output.contains("forced task operation requires the kimura recovery key on stdin"));
    assert!(output.contains(&format!(
        "kimura task pause 1 --force < \"{}\"",
        key_path.display()
    )));
    assert!(key_path.exists());
}

// @verifies TASK_WORKSPACE.AUTHORITY_RECOVERY.HUMAN_ONLY_RECOVERY_AUTHORITY_LIVES_IN_USER_LOCAL_XDG_STATE
#[test]
fn recovery_key_lives_in_the_resolved_user_local_xdg_state_root() {
    let repo_root = unique_temp_dir("recovery-xdg-root");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "left", "open"]);

    let _ = run_err_with_input(&repo_root, &["task", "pause", "1", "--force"], b"");
    let key_path = recovery_key_path(&repo_root);
    assert!(key_path.exists());
    assert!(key_path.starts_with(signoff_state_home(&repo_root).join("kimura")));
    assert!(!key_path.starts_with(repo_root.join(".kimura")));
}

// @verifies TASK_WORKSPACE.AUTHORITY_RECOVERY.FORCE_OPERATIONS_READ_RECOVERY_KEY_FROM_STDIN
#[test]
fn forced_task_operations_accept_recovery_authority_from_stdin() {
    let repo_root = unique_temp_dir("recovery-stdin");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "left", "open"]);
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"recovery-stdin-key");

    let missing_stdin = run_err_with_input(&repo_root, &["task", "pause", "1", "--force"], b"");
    assert!(missing_stdin.contains("requires the kimura recovery key on stdin"));

    let output = run_ok_with_input(
        &repo_root,
        &["task", "pause", "1", "--force"],
        b"recovery-stdin-key",
    );
    assert!(output.contains("Paused task 1 in workspace task-1"));
    assert!(workspace_paused(&repo_root, "task-1"));
}

// @verifies LIFECYCLE.TASK_PAUSE.FORCE_WITH_RECOVERY_KEY_PAUSES_STRANDED_TASKS
#[test]
fn task_pause_force_with_recovery_key_pauses_a_stranded_failed_open_task() {
    let repo_root = unique_temp_dir("recovery-force-pause");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "left", "open"]);
    write_file(&repo_root, "draft.txt", "unfinished\n");
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"recovery-pause-key");

    let output = run_ok_with_input(
        &repo_root,
        &["task", "pause", "1", "--force"],
        b"recovery-pause-key",
    );
    assert!(output.contains("Paused task 1 in workspace task-1"));
    assert!(workspace_paused(&repo_root, "task-1"));
    assert!(!local_state_path(&repo_root, "task-1").exists());
    assert!(!execution_authorization_path(&repo_root, "task-1").exists());
    assert!(!active_task_workspace_lease_path(&repo_root).exists());

    let status = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["task", "status"],
        &[(
            String::from("KIMURA_WORKSPACE_NAME"),
            String::from("task-1"),
        )],
    ));
    assert!(status.contains("Paused task: 1"));

    let artifact = newest_recovery_artifact(&repo_root);
    assert_eq!(artifact["task_id"].as_str().unwrap_or_default(), "1");
    assert_eq!(artifact["action"].as_str().unwrap_or_default(), "pause");
    assert_eq!(artifact["local_mode"].as_str().unwrap_or_default(), "do");
}

// @verifies TASK_WORKSPACE.AUTHORITY_RECOVERY.FORCE_REVOKES_STRANDED_TASK_WORKSPACE_AUTHORITY
#[test]
fn force_pause_revokes_stranded_task_workspace_authority() {
    let repo_root = unique_temp_dir("recovery-revoke-authority");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "left", "open"]);
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"recovery-revoke-key");

    run_ok_with_input(
        &repo_root,
        &["task", "pause", "1", "--force"],
        b"recovery-revoke-key",
    );

    assert!(!active_task_workspace_lease_path(&repo_root).exists());
    let sessions_dir = session_credentials_dir(&repo_root);
    let session_entries = fs::read_dir(&sessions_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .collect::<Vec<_>>();
    assert!(session_entries.is_empty());

    let current_dir = current_session_dir(&repo_root);
    let current_entries = fs::read_dir(&current_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .collect::<Vec<_>>();
    assert!(current_entries.is_empty());
}

// @verifies LIFECYCLE.TASK_CANCEL.FORCE_WITH_RECOVERY_KEY_CLEANS_STRANDED_RUNTIME_BEFORE_CANCEL
#[test]
fn task_cancel_force_with_recovery_key_cleans_stranded_runtime_before_canceling() {
    let repo_root = unique_temp_dir("recovery-force-cancel");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "left", "open"]);
    write_file(&repo_root, "draft.txt", "unfinished\n");
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"recovery-cancel-key");

    let output = run_ok_with_input(
        &repo_root,
        &["task", "cancel", "1", "--force"],
        b"recovery-cancel-key",
    );
    assert!(output.contains("Task cancel result: 1"));
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(!local_state_path(&repo_root, "task-1").exists());
    assert!(!execution_authorization_path(&repo_root, "task-1").exists());
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "task-1")),
        ""
    );

    let artifact = newest_recovery_artifact(&repo_root);
    assert_eq!(artifact["task_id"].as_str().unwrap_or_default(), "1");
    assert_eq!(artifact["action"].as_str().unwrap_or_default(), "cancel");
}

// @verifies TASK_WORKSPACE.AUTHORITY_RECOVERY.FORCE_CLOSE_DOES_NOT_SYNTHESIZE_ORDINARY_PROGRESS
#[test]
fn force_cancel_closes_stranded_runtime_without_synthesizing_done_progress() {
    let repo_root = unique_temp_dir("recovery-no-synthetic-progress");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "left", "open"]);
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"recovery-no-progress-key");

    run_ok_with_input(
        &repo_root,
        &["task", "cancel", "1", "--force"],
        b"recovery-no-progress-key",
    );

    let archived = archived_task_file(&repo_root, "1");
    assert_eq!(
        archived
            .get("do_history")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or_default(),
        0
    );
    assert_eq!(
        archived
            .get("archived_tries")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or_default(),
        0
    );
}

// @verifies TASK_WORKSPACE.AUTHORITY_RECOVERY.CANNOT_AUTHORIZE_ORDINARY_LOCAL_EXECUTION
#[test]
fn recovery_authority_does_not_stand_in_for_ordinary_execution_or_task_approval() {
    let repo_root = unique_temp_dir("recovery-cannot-authorize-ordinary-execution");
    init_started_task(&repo_root, "1");
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"recovery-cannot-authorize-key");
    let task_home = active_workspace_root(&repo_root);

    let do_output = run_err_in_with_input(
        &task_home,
        &["do", "new", "scope"],
        b"recovery-cannot-authorize-key",
    );
    assert!(do_output.contains("requires an active task-workspace session credential"));

    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(toml::map::Map::from_iter([
            ("id".to_string(), Value::String("review".to_string())),
            ("type".to_string(), Value::String("review".to_string())),
            (
                "description".to_string(),
                Value::String("privileged review required".to_string()),
            ),
            (
                "reviewer_profile".to_string(),
                Value::String("maintainer".to_string()),
            ),
            ("status".to_string(), Value::String("pending".to_string())),
        ]))],
    );
    let check_output = combined_output(&run_cli_with_input(
        &repo_root,
        &["task", "check", "1"],
        b"recovery-cannot-authorize-key",
    ));
    assert!(check_output.contains("Ready to accept: no"));
    assert!(check_output.contains("Pending privileged approval:"));
}

// @verifies TASK_WORKSPACE.AUTHORITY_RECOVERY.CANNOT_MUTATE_IMMUTABLE_TASK_CONTRACT
#[test]
fn force_pause_preserves_the_immutable_task_contract() {
    let repo_root = unique_temp_dir("recovery-preserves-contract");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "left", "open"]);
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"recovery-preserves-contract-key");

    let mut task = task_file(&repo_root, "1");
    {
        let root = task
            .as_table_mut()
            .expect("task root should be a TOML table");
        root.insert(
            "description".to_string(),
            Value::String("immutable description".to_string()),
        );
        root.insert(
            "planned_work".to_string(),
            Value::Array(vec![Value::String("keep contract stable".to_string())]),
        );
    }
    let context = ensure_table(&mut task, "context");
    context.insert(
        "refs".to_string(),
        Value::Array(vec![Value::String("specs/task_workspace.rs".to_string())]),
    );
    context.insert(
        "guidance".to_string(),
        Value::Array(vec![Value::String("do not mutate contract".to_string())]),
    );
    task.as_table_mut()
        .expect("task root should be a TOML table")
        .insert(
            "acceptance".to_string(),
            Value::Array(vec![Value::Table(toml::map::Map::from_iter([
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("contract remains stable".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("scripts/verify.sh".to_string()),
                ),
                ("status".to_string(), Value::String("pending".to_string())),
            ]))]),
        );
    write_task_file(&repo_root, "1", &task);
    let before = task_file(&repo_root, "1");
    let before_digest = before["contract_digest"]
        .as_str()
        .unwrap_or_default()
        .to_string();

    run_ok_with_input(
        &repo_root,
        &["task", "pause", "1", "--force"],
        b"recovery-preserves-contract-key",
    );

    let after = task_file(&repo_root, "1");
    assert_eq!(
        after["contract_digest"].as_str().unwrap_or_default(),
        before_digest
    );
    assert_eq!(after["description"], before["description"]);
    assert_eq!(after["planned_work"], before["planned_work"]);
    assert_eq!(after["context"], before["context"]);
    assert_eq!(
        acceptance_contract_items(&after),
        acceptance_contract_items(&before)
    );
}
