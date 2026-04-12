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

fn newest_repair_artifact(repo_root: &std::path::Path) -> JsonValue {
    let mut entries = fs::read_dir(repair_artifacts_dir(repo_root))
        .expect("repair artifacts dir should exist")
        .flatten()
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    entries.sort();
    let path = entries
        .pop()
        .expect("expected at least one repair artifact");
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read repair artifact {}: {err}", path.display()));
    serde_json::from_str(&raw)
        .unwrap_or_else(|err| panic!("failed to parse repair artifact {}: {err}", path.display()))
}

// @verifies TASK_WORKSPACE.REPAIR.MISSING_STDIN_KEY_GUIDES_TO_RESOLVED_XDG_KEY_PATH
#[test]
fn forced_task_operations_without_stdin_key_render_exact_resolved_recovery_key_path() {
    let repo_root = unique_temp_dir("repair-guidance");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "left", "open"]);

    let output = run_err_with_input(&repo_root, &["task", "pause", "1", "--force"], b"");
    let key_path = recovery_key_path(&repo_root);
    assert!(output.contains("forced task operation requires the kimura recovery key on stdin"));
    assert!(output.contains(&format!(
        "kimura task pause 1 --force < \"{}\"",
        key_path.display()
    )));
    assert!(key_path.exists());
}

// @verifies TASK_WORKSPACE.REPAIR.HUMAN_ONLY_REPAIR_AUTHORITY_LIVES_IN_USER_LOCAL_XDG_STATE
#[test]
fn recovery_key_lives_in_the_resolved_user_local_xdg_state_root() {
    let repo_root = unique_temp_dir("repair-xdg-root");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "left", "open"]);

    let _ = run_err_with_input(&repo_root, &["task", "pause", "1", "--force"], b"");
    let key_path = recovery_key_path(&repo_root);
    assert!(key_path.exists());
    assert!(key_path.starts_with(signoff_state_home(&repo_root).join("kimura")));
    assert!(!key_path.starts_with(repo_root.join(".kimura")));
}

// @verifies TASK_WORKSPACE.REPAIR.FORCE_OPERATIONS_READ_RECOVERY_KEY_FROM_STDIN
#[test]
fn forced_task_operations_accept_recovery_authority_from_stdin() {
    let repo_root = unique_temp_dir("repair-stdin");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "left", "open"]);
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"repair-stdin-key");

    let output = run_ok_with_input(
        &repo_root,
        &["task", "pause", "1", "--force"],
        b"repair-stdin-key",
    );
    assert!(output.contains("Paused task 1 in workspace default"));
    assert!(workspace_paused(&repo_root, "default"));
}

// @verifies LIFECYCLE.TASK_PAUSE.FORCE_WITH_RECOVERY_KEY_PAUSES_STRANDED_TASKS
#[test]
fn task_pause_force_with_recovery_key_pauses_a_stranded_failed_open_task() {
    let repo_root = unique_temp_dir("repair-force-pause");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "left", "open"]);
    write_file(&repo_root, "draft.txt", "unfinished\n");
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"repair-pause-key");

    let output = run_ok_with_input(
        &repo_root,
        &["task", "pause", "1", "--force"],
        b"repair-pause-key",
    );
    assert!(output.contains("Paused task 1 in workspace default"));
    assert!(workspace_paused(&repo_root, "default"));
    assert!(!local_state_path(&repo_root, "default").exists());
    assert!(!lease_state_path(&repo_root, "default").exists());
    assert!(!active_task_workspace_lease_path(&repo_root).exists());

    let status = run_ok(&repo_root, &["task", "status"]);
    assert!(status.contains("Paused task: 1"));

    let artifact = newest_repair_artifact(&repo_root);
    assert_eq!(artifact["task_id"].as_str().unwrap_or_default(), "1");
    assert_eq!(artifact["action"].as_str().unwrap_or_default(), "pause");
    assert_eq!(artifact["local_mode"].as_str().unwrap_or_default(), "do");
}

// @verifies TASK_WORKSPACE.REPAIR.FORCE_REVOKES_STRANDED_TASK_WORKSPACE_AUTHORITY
#[test]
fn force_pause_revokes_stranded_task_workspace_authority() {
    let repo_root = unique_temp_dir("repair-revoke-authority");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "left", "open"]);
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"repair-revoke-key");

    run_ok_with_input(
        &repo_root,
        &["task", "pause", "1", "--force"],
        b"repair-revoke-key",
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
    let repo_root = unique_temp_dir("repair-force-cancel");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "left", "open"]);
    write_file(&repo_root, "draft.txt", "unfinished\n");
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"repair-cancel-key");

    let output = run_ok_with_input(
        &repo_root,
        &["task", "cancel", "1", "--force"],
        b"repair-cancel-key",
    );
    assert!(output.contains("Task cancel result: 1"));
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(!local_state_path(&repo_root, "default").exists());
    assert!(!lease_state_path(&repo_root, "default").exists());
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "default")),
        ""
    );

    let artifact = newest_repair_artifact(&repo_root);
    assert_eq!(artifact["task_id"].as_str().unwrap_or_default(), "1");
    assert_eq!(artifact["action"].as_str().unwrap_or_default(), "cancel");
}

// @verifies TASK_WORKSPACE.REPAIR.FORCE_CLOSE_DOES_NOT_SYNTHESIZE_ORDINARY_PROGRESS
#[test]
fn force_cancel_closes_stranded_runtime_without_synthesizing_done_progress() {
    let repo_root = unique_temp_dir("repair-no-synthetic-progress");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "left", "open"]);
    strand_active_task(&repo_root);
    write_recovery_key(&repo_root, b"repair-no-progress-key");

    run_ok_with_input(
        &repo_root,
        &["task", "cancel", "1", "--force"],
        b"repair-no-progress-key",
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
