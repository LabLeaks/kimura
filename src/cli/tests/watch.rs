mod common;

use std::fs;
use std::time::Duration;

use common::*;

// @verifies WATCH.RESTORES_UNAUTHORIZED_PROTECTED_CHANGES
#[test]
fn watcher_restores_unauthorized_protected_changes_and_records_restore() {
    let repo_root = unique_temp_dir("watch-unauthorized-restore");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "protected.txt", "base\n");
    establish_jj_baseline(&repo_root, &["protected.txt"]);

    run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);

    write_file(&repo_root, "protected.txt", "unauthorized\n");
    write_file(&repo_root, "notes.txt", "unprotected\n");

    wait_until(
        "watcher to restore protected path",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "protected.txt").as_deref() == Some("base\n"),
    );

    assert_eq!(read_file(&repo_root, "notes.txt"), "unprotected\n");

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Protected writes authorized: no"));
    assert!(status.contains("Last restore paths: protected.txt"));

    let state = watch_runtime_state(&repo_root, "default");
    assert!(!state["last_restore_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert_eq!(
        state["last_restore_paths"]
            .as_array()
            .expect("last_restore_paths should be an array")
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>(),
        vec!["protected.txt"]
    );
}

// @verifies WATCH.ALLOWS_PROTECTED_CHANGES_WITH_MATCHING_TASK_LEASE
#[test]
fn watcher_allows_protected_changes_with_matching_task_lease() {
    let repo_root = unique_temp_dir("watch-authorized-lease");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "protected.txt", "base\n");
    establish_jj_baseline(&repo_root, &["protected.txt"]);

    run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    run_ok(&repo_root, &["do", "authorized", "write"]);
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);
    let heartbeat_before = watch_runtime_state(&repo_root, "default")["heartbeat_at"]
        .as_str()
        .unwrap_or_default()
        .to_string();

    write_file(&repo_root, "protected.txt", "authorized\n");
    wait_until(
        "watcher to complete a heartbeat after authorized protected write",
        Duration::from_secs(5),
        || {
            let state = watch_runtime_state(&repo_root, "default");
            state["heartbeat_at"].as_str().unwrap_or_default() != heartbeat_before
                && try_read_file(&repo_root, "protected.txt").as_deref() == Some("authorized\n")
        },
    );

    assert_eq!(read_file(&repo_root, "protected.txt"), "authorized\n");

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Protected writes authorized: yes"));
    assert!(status.contains("Authorization signature valid: yes"));
    assert!(status.contains("Authorized task: 1"));
    assert!(!status.contains("Last restore paths: protected.txt"));
}

// @verifies WATCH.DENIES_PROTECTED_CHANGES_ON_LEASE_MISMATCH
#[test]
fn watcher_denies_protected_changes_when_lease_task_mismatches_active_task() {
    let repo_root = unique_temp_dir("watch-lease-mismatch");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "protected.txt", "base\n");
    establish_jj_baseline(&repo_root, &["protected.txt"]);

    run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    run_ok(&repo_root, &["do", "mismatched", "lease"]);
    write_workspace_task_id(&repo_root, "default", "2");
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);

    write_file(&repo_root, "protected.txt", "should restore\n");

    wait_until(
        "watcher to restore mismatched protected path",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "protected.txt").as_deref() == Some("base\n"),
    );

    assert_eq!(read_file(&repo_root, "protected.txt"), "base\n");

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Active task: 2"));
    assert!(status.contains("Protected writes authorized: no"));
    assert!(status.contains("Authorization signature valid: yes"));
    assert!(status.contains("Authorized task: 1"));
    assert!(status.contains("Last restore paths: protected.txt"));
}

// @verifies WATCH.DENIES_TAMPERED_AUTHORIZATION_SIGNATURES
#[test]
fn watcher_denies_protected_changes_when_authorization_signature_is_tampered() {
    let repo_root = unique_temp_dir("watch-tampered-authorization");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "protected.txt", "base\n");
    establish_jj_baseline(&repo_root, &["protected.txt"]);

    run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    run_ok(&repo_root, &["do", "authorized", "write"]);

    let mut lease = fs::read_to_string(lease_state_path(&repo_root, "default"))
        .expect("failed to read authorization state")
        .parse::<Value>()
        .expect("failed to parse authorization state");
    let root = lease
        .as_table_mut()
        .expect("authorization state should be a TOML table");
    root.insert(
        "signature".to_string(),
        Value::String("tampered-signature".to_string()),
    );
    write_lease_state_value(&repo_root, "default", &lease);

    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);
    write_file(
        &repo_root,
        "protected.txt",
        "tampered authorization write\n",
    );

    wait_until(
        "watcher to restore protected path after authorization tamper",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "protected.txt").as_deref() == Some("base\n"),
    );

    let status = watch.status();
    assert!(status.contains("Protected writes authorized: no"));
    assert!(status.contains("Authorization signature valid: no"));
    assert!(status.contains("Last restore paths: protected.txt"));
}

// @verifies WATCH.APPLIES_SESSION_ADDITIONS_AND_IGNORES
#[test]
fn watcher_applies_session_additions_and_ignores() {
    let repo_root = unique_temp_dir("watch-session-overlays");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "added.txt", "base add\n");
    write_file(&repo_root, "ignored.txt", "base ignore\n");
    establish_jj_baseline(&repo_root, &["added.txt", "ignored.txt"]);

    run_ok(&repo_root, &["watch", "add", "ignored.txt"]);
    let watch = WatchGuard::start(
        &repo_root,
        &[
            "--poll-ms",
            "50",
            "--add",
            "added.txt",
            "--ignore",
            "ignored.txt",
        ],
    );

    write_file(&repo_root, "added.txt", "restore me\n");
    write_file(&repo_root, "ignored.txt", "keep me\n");

    wait_until(
        "watcher to restore session-added protected path",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "added.txt").as_deref() == Some("base add\n"),
    );

    assert_eq!(read_file(&repo_root, "ignored.txt"), "keep me\n");

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Session additions: added.txt"));
    assert!(status.contains("Session ignores: ignored.txt"));
    assert!(status.contains("Last restore paths: added.txt"));
}

// @verifies WATCH.SCOPE_COMMANDS_RENDER_EXPLICIT_SCOPE
#[test]
fn watch_scope_commands_use_explicit_scope_rendering() {
    let repo_root = unique_temp_dir("watch-scope-rendering");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let add_output = run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    assert!(add_output.contains("Updated protected watch scopes."));
    assert!(add_output.contains("Protected watch scopes:"));
    assert!(add_output.contains("- protected.txt"));

    let list_output = run_ok(&repo_root, &["watch", "list"]);
    assert!(list_output.contains("Protected watch scopes:"));
    assert!(list_output.contains("- protected.txt"));

    let remove_output = run_ok(&repo_root, &["watch", "remove", "protected.txt"]);
    assert!(remove_output.contains("Updated protected watch scopes."));
    assert!(remove_output.contains("Protected watch scopes:"));
    assert!(remove_output.contains("- (none)"));
}

// @verifies WATCH.FAILS_CLOSED_AFTER_STATE_DIRECTORY_DELETION
#[test]
fn watcher_fails_closed_when_kimura_state_directory_is_deleted() {
    let repo_root = unique_temp_dir("watch-fail-closed");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "protected.txt", "base\n");
    establish_jj_baseline(&repo_root, &["protected.txt"]);

    run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);
    wait_until(
        "watcher to report running before .kimura deletion",
        Duration::from_secs(5),
        || watch.status().contains("Watcher running: yes"),
    );

    remove_dir_all_eventually(
        &repo_root.join(".kimura"),
        "removing .kimura while watcher is active",
    );
    write_file(&repo_root, "protected.txt", "unauthorized after delete\n");

    wait_until(
        "watcher to restore protected path after .kimura deletion",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "protected.txt").as_deref() == Some("base\n"),
    );

    write_file(
        &repo_root,
        "protected.txt",
        "second unauthorized after delete\n",
    );
    wait_until(
        "watcher to keep restoring after .kimura deletion",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "protected.txt").as_deref() == Some("base\n"),
    );
}
