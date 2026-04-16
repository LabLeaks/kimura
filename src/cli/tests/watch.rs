/**
@module KIMURA.TESTS.WATCH
Integration tests that verify watcher control commands and JJ-visible write reconciliation behavior.
*/
// @fileimplements KIMURA.TESTS.WATCH
mod common;

use std::fs;
use std::time::Duration;

use common::*;

// @verifies WATCH.COMMAND.START_REPORTS_RUNNING_REPO_WATCHER_STATUS
#[test]
fn watch_start_reports_running_repo_watcher_status() {
    let repo_root = unique_temp_dir("watch-start-command");
    init_started_task(&repo_root, "1");

    let output = run_cli(&repo_root, &["watch", "start", "--poll-ms", "50"]);
    assert!(output.status.success(), "{}", combined_output(&output));

    let rendered = combined_output(&output);
    assert!(rendered.contains("Started repo watcher"));
    assert!(rendered.contains("Watcher running: yes"));
    assert!(rendered.contains("Scope: repo"));
    wait_until(
        "repo watcher to report observed workspaces",
        Duration::from_secs(5),
        || run_ok(&repo_root, &["watch", "status"]).contains("Observed workspaces: task-1"),
    );

    let _ = run_cli(&repo_root, &["watch", "stop"]);
}

// @verifies WATCH.COMMAND.STATUS_REPORTS_RUNNING_AND_STOPPED_REPO_WATCHER_STATES
#[test]
fn watch_status_reports_running_and_stopped_repo_watcher_states() {
    let repo_root = unique_temp_dir("watch-status-command");
    init_started_task(&repo_root, "1");

    let stopped = run_cli(&repo_root, &["watch", "status"]);
    assert!(!stopped.status.success(), "{}", combined_output(&stopped));
    let stopped_rendered = combined_output(&stopped);
    assert!(stopped_rendered.contains("Scope: repo"));
    assert!(stopped_rendered.contains("Watcher running: no"));

    let started = run_cli(&repo_root, &["watch", "start", "--poll-ms", "50"]);
    assert!(started.status.success(), "{}", combined_output(&started));

    let running = run_cli(&repo_root, &["watch", "status"]);
    assert!(running.status.success(), "{}", combined_output(&running));
    let running_rendered = combined_output(&running);
    assert!(running_rendered.contains("Scope: repo"));
    assert!(running_rendered.contains("Watcher running: yes"));
    wait_until(
        "repo watcher to report observed workspaces",
        Duration::from_secs(5),
        || run_ok(&repo_root, &["watch", "status"]).contains("Observed workspaces: task-1"),
    );

    let stop_output = run_cli(&repo_root, &["watch", "stop"]);
    assert!(
        stop_output.status.success(),
        "{}",
        combined_output(&stop_output)
    );
}

// @verifies WATCH.COMMAND.STOP_STOPS_THE_RUNNING_REPO_WATCHER
#[test]
fn watch_stop_stops_the_running_repo_watcher() {
    let repo_root = unique_temp_dir("watch-stop-command");
    init_started_task(&repo_root, "1");

    let start_output = run_cli(&repo_root, &["watch", "start", "--poll-ms", "50"]);
    assert!(
        start_output.status.success(),
        "{}",
        combined_output(&start_output)
    );

    let stop_output = run_cli(&repo_root, &["watch", "stop"]);
    assert!(
        stop_output.status.success(),
        "{}",
        combined_output(&stop_output)
    );
    let rendered = combined_output(&stop_output);
    assert!(rendered.contains("Stopped repo watcher"));
    assert!(rendered.contains("Watcher running: no"));
}

// @verifies WATCH.COMMAND.REPO_WATCHER_COVERS_TASK_WORKSPACES_STARTED_LATER
#[test]
fn repo_watcher_covers_task_workspaces_started_later() {
    let repo_root = unique_temp_dir("watch-later-task-workspace");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let start_output = run_cli(&repo_root, &["watch", "start", "--poll-ms", "50"]);
    assert!(
        start_output.status.success(),
        "{}",
        combined_output(&start_output)
    );
    assert!(combined_output(&start_output).contains("Started repo watcher"));

    run_ok(&repo_root, &["task", "create", "watched", "task"]);
    run_ok(&repo_root, &["task", "start", "1"]);
    let task_home = managed_workspace_path(&repo_root, "1");
    fs::write(task_home.join("notes.txt"), "unauthorized\n")
        .expect("failed to write unauthorized task content");

    wait_until(
        "repo watcher to restore later task workspace content",
        Duration::from_secs(5),
        || !task_home.join("notes.txt").exists(),
    );

    wait_until(
        "repo watcher to report later task workspace",
        Duration::from_secs(5),
        || run_ok(&repo_root, &["watch", "status"]).contains("Observed workspaces: task-1"),
    );
    let status = run_ok(&repo_root, &["watch", "status"]);
    assert!(status.contains("Scope: repo"));
    assert!(status.contains("Observed workspaces: task-1"));
    assert!(status.contains("Last restore workspace: task-1"));

    let _ = run_cli(&repo_root, &["watch", "stop"]);
}

// @verifies WATCH.COMMAND.REJECTS_EMPTY_WORKSPACE_OVERRIDE
#[test]
fn watch_commands_reject_empty_workspace_override() {
    let repo_root = unique_temp_dir("watch-empty-workspace-override");
    init_started_task(&repo_root, "1");

    for args in [
        vec!["watch", "start", "--workspace", ""],
        vec!["watch", "status", "--workspace", ""],
        vec!["watch", "stop", "--workspace", ""],
    ] {
        let output = run_cli(&repo_root, &args);
        assert!(
            !output.status.success(),
            "command unexpectedly succeeded: {:?}\n{}",
            args,
            combined_output(&output)
        );
        assert!(
            combined_output(&output).contains("watch workspace override cannot be empty"),
            "{}",
            combined_output(&output)
        );
    }
}

// @verifies WATCH.RESTORES_WORKSPACE_WRITES_WITHOUT_ACTIVE_LOCAL_EXECUTION
#[test]
fn watcher_restores_jj_visible_workspace_writes_without_active_local_execution() {
    let repo_root = unique_temp_dir("watch-unauthorized-restore");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");
    fs::write(task_one_home.join("protected.txt"), "base\n")
        .expect("failed to write protected baseline");
    establish_jj_baseline_in(&task_one_home, &["protected.txt"]);

    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);

    fs::write(task_one_home.join("protected.txt"), "unauthorized\n")
        .expect("failed to write unauthorized protected content");
    fs::write(task_one_home.join("notes.txt"), "unprotected\n")
        .expect("failed to write unprotected content");

    wait_until(
        "watcher to restore jj-visible workspace paths",
        Duration::from_secs(5),
        || {
            fs::read_to_string(task_one_home.join("protected.txt"))
                .ok()
                .as_deref()
                == Some("base\n")
                && !task_one_home.join("notes.txt").exists()
        },
    );

    assert_eq!(
        fs::read_to_string(task_one_home.join("protected.txt"))
            .expect("failed to read protected.txt"),
        "base\n"
    );
    assert!(!task_one_home.join("notes.txt").exists());

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Workspace writes authorized: no"));

    wait_until(
        "watcher to record restored workspace paths",
        Duration::from_secs(10),
        || {
            let state = watch_runtime_state(&repo_root, "task-1");
            let restored = state
                .get("last_restore_paths")
                .and_then(Value::as_array)
                .map(|paths| paths.iter().filter_map(Value::as_str).collect::<Vec<_>>())
                .unwrap_or_default();
            state
                .get("last_restore_at")
                .and_then(Value::as_str)
                .map(|value| !value.is_empty())
                .unwrap_or(false)
                && restored.contains(&"notes.txt")
                && restored.contains(&"protected.txt")
        },
    );
    let state = watch_runtime_state(&repo_root, "task-1");
    let last_restore_at = state
        .get("last_restore_at")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("missing last_restore_at in watch state: {state}"));
    assert!(!last_restore_at.is_empty());
}

// @verifies WATCH.ALLOWS_WORKSPACE_WRITES_WITH_ACTIVE_LOCAL_EXECUTION
#[test]
fn watcher_allows_jj_visible_workspace_writes_with_active_local_execution() {
    let repo_root = unique_temp_dir("watch-authorized-lease");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");
    fs::write(task_one_home.join("protected.txt"), "base\n")
        .expect("failed to write protected baseline");
    establish_jj_baseline_in(&task_one_home, &["protected.txt"]);

    run_ok_in_active_workspace(&repo_root, &["do", "authorized", "write"]);
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);
    let heartbeat_before = watch_runtime_state(&repo_root, "task-1")["heartbeat_at"]
        .as_str()
        .unwrap_or_default()
        .to_string();

    fs::write(task_one_home.join("protected.txt"), "authorized\n")
        .expect("failed to write authorized protected content");
    wait_until(
        "watcher to complete a heartbeat after authorized protected write",
        Duration::from_secs(5),
        || {
            let state = watch_runtime_state(&repo_root, "task-1");
            state["heartbeat_at"].as_str().unwrap_or_default() != heartbeat_before
                && fs::read_to_string(task_one_home.join("protected.txt"))
                    .ok()
                    .as_deref()
                    == Some("authorized\n")
        },
    );

    assert_eq!(
        fs::read_to_string(task_one_home.join("protected.txt"))
            .expect("failed to read protected.txt"),
        "authorized\n"
    );

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Workspace writes authorized: yes"));
    assert!(status.contains("Authorization signature valid: yes"));
    assert!(status.contains("Authorized task: 1"));
    assert!(!status.contains("Last restore paths: protected.txt"));
}

// @verifies WATCH.ROLLBACKS_ARE_WORKSPACE_ISOLATED
#[test]
fn watcher_rollbacks_are_isolated_to_the_observed_workspace() {
    let repo_root = unique_temp_dir("watch-workspace-isolation");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);
    run_ok_in(&sibling, &["task", "start", "2"]);
    let task_two_home = managed_workspace_path(&repo_root, "2");

    fs::write(task_one_home.join("shared.txt"), "task one base\n")
        .expect("failed to write task one baseline");
    establish_jj_baseline_in(&task_one_home, &["shared.txt"]);

    fs::write(task_two_home.join("shared.txt"), "task two base\n")
        .expect("failed to write task two baseline");
    establish_jj_baseline_in(&task_two_home, &["shared.txt"]);

    run_ok_in(&task_two_home, &["do", "authorized", "workspace-two"]);
    let watch = WatchGuard::start_for_workspace(&repo_root, "task-1", &["--poll-ms", "50"]);

    fs::write(task_one_home.join("shared.txt"), "task one unauthorized\n")
        .expect("failed to write unauthorized task one content");
    fs::write(task_two_home.join("shared.txt"), "task two authorized\n")
        .expect("failed to write authorized task two content");

    wait_until(
        "watcher to restore only the unauthorized workspace write",
        Duration::from_secs(5),
        || {
            fs::read_to_string(task_one_home.join("shared.txt"))
                .ok()
                .as_deref()
                == Some("task one base\n")
                && fs::read_to_string(task_two_home.join("shared.txt"))
                    .ok()
                    .as_deref()
                    == Some("task two authorized\n")
        },
    );

    assert_eq!(
        fs::read_to_string(task_one_home.join("shared.txt"))
            .expect("failed to read task one shared file"),
        "task one base\n"
    );
    assert_eq!(
        fs::read_to_string(task_two_home.join("shared.txt"))
            .expect("failed to read task two shared file"),
        "task two authorized\n"
    );

    let status = watch.status();
    assert!(status.contains("Workspace: task-1"));
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Workspace writes authorized: no"));
}

// @verifies WATCH.DENIES_WORKSPACE_WRITES_ON_AUTHORIZATION_TASK_MISMATCH
#[test]
fn watcher_denies_workspace_writes_when_authorization_task_mismatches_active_task() {
    let repo_root = unique_temp_dir("watch-lease-mismatch");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");
    fs::write(task_one_home.join("protected.txt"), "base\n")
        .expect("failed to write protected baseline");
    establish_jj_baseline_in(&task_one_home, &["protected.txt"]);

    run_ok_in_active_workspace(&repo_root, &["do", "mismatched", "lease"]);
    write_workspace_task_id(&repo_root, "task-1", "2");
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);

    fs::write(task_one_home.join("protected.txt"), "should restore\n")
        .expect("failed to write mismatched protected content");

    wait_until(
        "watcher to restore mismatched protected path",
        Duration::from_secs(5),
        || {
            fs::read_to_string(task_one_home.join("protected.txt"))
                .ok()
                .as_deref()
                == Some("base\n")
        },
    );

    assert_eq!(
        fs::read_to_string(task_one_home.join("protected.txt"))
            .expect("failed to read protected.txt"),
        "base\n"
    );

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Active task: 2"));
    assert!(status.contains("Workspace writes authorized: no"));
    assert!(status.contains("Authorization signature valid: yes"));
    assert!(status.contains("Authorized task: 1"));
    let state = watch_runtime_state(&repo_root, "task-1");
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

// @verifies WATCH.DENIES_TAMPERED_AUTHORIZATION_SIGNATURES
#[test]
fn watcher_denies_workspace_writes_when_authorization_signature_is_tampered() {
    let repo_root = unique_temp_dir("watch-tampered-authorization");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");
    fs::write(task_one_home.join("protected.txt"), "base\n")
        .expect("failed to write protected baseline");
    establish_jj_baseline_in(&task_one_home, &["protected.txt"]);

    run_ok_in_active_workspace(&repo_root, &["do", "authorized", "write"]);

    let mut authorization = fs::read_to_string(execution_authorization_path(&repo_root, "task-1"))
        .expect("failed to read authorization state")
        .parse::<Value>()
        .expect("failed to parse authorization state");
    let root = authorization
        .as_table_mut()
        .expect("authorization state should be a TOML table");
    root.insert(
        "signature".to_string(),
        Value::String("tampered-signature".to_string()),
    );
    write_execution_authorization_value(&repo_root, "task-1", &authorization);

    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);
    fs::write(
        task_one_home.join("protected.txt"),
        "tampered authorization write\n",
    )
    .expect("failed to write tampered protected content");

    wait_until(
        "watcher to restore protected path after authorization tamper",
        Duration::from_secs(5),
        || {
            fs::read_to_string(task_one_home.join("protected.txt"))
                .ok()
                .as_deref()
                == Some("base\n")
        },
    );

    let status = watch.status();
    assert!(status.contains("Workspace writes authorized: no"));
    assert!(status.contains("Authorization signature valid: no"));
    let state = watch_runtime_state(&repo_root, "task-1");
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

// @verifies WATCH.IGNORES_JJ_IGNORED_PATHS
#[test]
fn watcher_ignores_jj_ignored_paths() {
    let repo_root = unique_temp_dir("watch-jj-ignored-paths");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");
    fs::write(task_one_home.join("tracked.txt"), "base tracked\n")
        .expect("failed to write tracked baseline");
    fs::write(task_one_home.join(".gitignore"), "ignored.txt\n")
        .expect("failed to write gitignore");
    establish_jj_baseline_in(&task_one_home, &["tracked.txt", ".gitignore"]);

    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);

    fs::write(task_one_home.join("tracked.txt"), "restore me\n")
        .expect("failed to write tracked content");
    fs::write(task_one_home.join("ignored.txt"), "keep me\n")
        .expect("failed to write ignored content");

    wait_until(
        "watcher to restore tracked path but ignore jj-ignored path",
        Duration::from_secs(5),
        || {
            fs::read_to_string(task_one_home.join("tracked.txt"))
                .ok()
                .as_deref()
                == Some("base tracked\n")
        },
    );

    assert_eq!(
        fs::read_to_string(task_one_home.join("ignored.txt")).expect("failed to read ignored.txt"),
        "keep me\n"
    );

    wait_until(
        "watcher to record restored tracked path",
        Duration::from_secs(5),
        || {
            let state = watch_runtime_state(&repo_root, "task-1");
            state
                .get("last_restore_paths")
                .and_then(Value::as_array)
                .map(|paths| {
                    paths
                        .iter()
                        .filter_map(Value::as_str)
                        .any(|path| path == "tracked.txt")
                })
                .unwrap_or(false)
        },
    );
    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Workspace writes authorized: no"));
}

// @verifies WATCH.FAILS_CLOSED_AFTER_STATE_DIRECTORY_DELETION
#[test]
fn watcher_fails_closed_when_kimura_state_directory_is_deleted() {
    let repo_root = unique_temp_dir("watch-fail-closed");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");
    fs::write(task_one_home.join("protected.txt"), "base\n")
        .expect("failed to write protected baseline");
    establish_jj_baseline_in(&task_one_home, &["protected.txt"]);

    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);
    wait_until(
        "watcher to report running before .kimura deletion",
        Duration::from_secs(5),
        || watch.status().contains("Watcher running: yes"),
    );

    #[cfg(unix)]
    clear_repo_control_plane_permission_friction_for_test(&repo_root);
    remove_dir_all_eventually(
        &repo_root.join(".kimura"),
        "removing .kimura while watcher is active",
    );
    let watch_state_path = repo_root
        .join(".kimura")
        .join("runtime")
        .join("watch")
        .join("task-1.toml");
    wait_until(
        "watcher to recreate runtime state after .kimura deletion",
        Duration::from_secs(20),
        || watch_state_path.exists(),
    );

    fs::write(
        task_one_home.join("protected.txt"),
        "unauthorized after delete\n",
    )
    .expect("failed to write unauthorized content after delete");

    wait_until(
        "watcher to restore workspace path after .kimura deletion",
        Duration::from_secs(20),
        || {
            fs::read_to_string(task_one_home.join("protected.txt"))
                .ok()
                .as_deref()
                == Some("base\n")
        },
    );

    fs::write(
        task_one_home.join("protected.txt"),
        "second unauthorized after delete\n",
    )
    .expect("failed to write second unauthorized content after delete");
    wait_until(
        "watcher to keep restoring after .kimura deletion",
        Duration::from_secs(20),
        || {
            fs::read_to_string(task_one_home.join("protected.txt"))
                .ok()
                .as_deref()
                == Some("base\n")
        },
    );
}
