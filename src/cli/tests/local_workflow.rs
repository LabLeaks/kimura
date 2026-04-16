/**
@module KIMURA.TESTS.LOCAL_EXECUTION
Integration tests that verify the do, try, done, undo, redo, and task-workspace lifecycle contract.
*/
// @fileimplements KIMURA.TESTS.LOCAL_EXECUTION
mod common;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use common::*;
use toml::map::Map;

fn session_credential_path(output: &str) -> String {
    output
        .lines()
        .find_map(|line| line.strip_prefix("Session credential path: "))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| panic!("missing session credential path in output:\n{output}"))
}

fn blocked_state_home_env(repo_root: &std::path::Path, label: &str) -> Vec<(String, String)> {
    let blocked = repo_root.join(format!("{label}-blocked-state"));
    std::fs::write(&blocked, "blocked\n").expect("failed to create blocked state path");
    vec![("XDG_STATE_HOME".to_string(), blocked.display().to_string())]
}

fn real_jj_binary() -> String {
    let output = Command::new("sh")
        .arg("-lc")
        .arg("command -v jj")
        .output()
        .expect("failed to locate jj");
    assert!(output.status.success(), "failed to locate jj");
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

// @verifies LOCAL.DO_TRY.ARCHIVED_TRY_PROMOTION_RESTORES_CONTENT
#[test]
fn archived_try_promotion_restores_archived_content_and_updates_task_binding() {
    let repo_root = unique_temp_dir("archived-try");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["try", "alpha", "path"]);
    std::fs::write(task_one_home.join("trial.txt"), "alpha try\n")
        .expect("failed to write alpha try contents");

    let second_try = run_ok_in_active_workspace(&repo_root, &["try", "beta", "path"]);
    assert!(second_try.contains("Archived try: 1"));

    let archived = archived_try_entry(&repo_root, "1", "1");
    assert!(!archived["change_id"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(!archived["commit_id"]
        .as_str()
        .unwrap_or_default()
        .is_empty());

    std::fs::write(task_one_home.join("trial.txt"), "beta try\n")
        .expect("failed to write beta try contents");
    let output = run_ok_in_active_workspace(&repo_root, &["do", "--try", "1"]);
    assert!(output.contains("Current execution focus"));
    assert!(output.contains("Local intent: alpha path"));

    assert_eq!(
        std::fs::read_to_string(task_one_home.join("trial.txt"))
            .expect("failed to read restored try contents"),
        "alpha try\n"
    );
    assert_eq!(
        task_change_id(&repo_root, "1"),
        current_jj_change_id_in(&task_one_home)
    );

    run_ok_in_active_workspace(&repo_root, &["done"]);
    assert!(!repo_root
        .join(".kimura")
        .join("runtime")
        .join("local")
        .join("task-1.toml")
        .exists());
}

// @verifies LOCAL.DO.FROM_ACTIVE_TRY_RESETS_TO_ORIGIN
#[test]
fn do_from_active_try_archives_current_try_and_resets_to_origin() {
    let repo_root = unique_temp_dir("do-from-try");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["try", "speculative", "path"]);
    let local_state = std::fs::read_to_string(local_state_path(&repo_root, "task-1"))
        .expect("failed to read local runtime state")
        .parse::<Value>()
        .expect("failed to parse local runtime state");
    let try_origin_commit_id = local_state["origin_commit_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    std::fs::write(task_one_home.join("trial.txt"), "speculative try\n")
        .expect("failed to write speculative try contents");

    let output = run_ok_in_active_workspace(&repo_root, &["do", "linear", "path"]);
    assert!(output.contains("Archived try: 1"));
    assert!(output.contains("Current execution focus"));
    assert!(output.contains("Local intent: linear path"));
    assert!(output.contains("Active local mode: do"));

    assert!(
        !task_one_home.join("trial.txt").exists(),
        "do from try should reset the working copy to the try origin"
    );
    assert_eq!(
        run_jj_ok_in(
            &task_one_home,
            &["log", "-r", "parents(@)", "--no-graph", "-T", "commit_id"]
        )
        .trim(),
        try_origin_commit_id
    );
    assert_eq!(
        task_change_id(&repo_root, "1"),
        current_jj_change_id_in(&task_one_home)
    );
}

// @verifies LOCAL.TRY.IDS_ARE_MONOTONIC_PER_TASK
#[test]
fn try_ids_are_monotonic_and_scoped_per_task() {
    let repo_root = unique_temp_dir("try-ids");
    init_started_task(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["try", "one"]);
    write_file(&repo_root, "trial.txt", "one\n");
    run_ok_in_active_workspace(&repo_root, &["try", "two"]);
    write_file(&repo_root, "trial.txt", "two\n");
    run_ok_in_active_workspace(&repo_root, &["try", "three"]);

    let task_one = task_file(&repo_root, "1");
    let archived_tries = task_one["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array");
    assert_eq!(archived_tries.len(), 2);
    assert_eq!(archived_tries[0]["id"].as_str().unwrap_or_default(), "1");
    assert_eq!(archived_tries[1]["id"].as_str().unwrap_or_default(), "2");
    let task_show = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(task_show.contains("Archived tries: 2"));

    run_ok_in_active_workspace(&repo_root, &["do", "--this"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);

    run_ok(&repo_root, &["task", "create", "second", "task", "--root"]);
    run_ok(&repo_root, &["task", "pause", "1"]);
    write_workspace_task_id(&repo_root, "default", "");
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok_in_active_workspace(&repo_root, &["try", "second-one"]);
    let task_two_home = managed_workspace_path(&repo_root, "2");
    std::fs::write(task_two_home.join("second.txt"), "task two\n")
        .expect("failed to write task two try contents");
    run_ok_in_active_workspace(&repo_root, &["try", "second-two"]);

    let task_two = task_file(&repo_root, "2");
    let archived_tries = task_two["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array");
    assert_eq!(archived_tries.len(), 1);
    assert_eq!(archived_tries[0]["id"].as_str().unwrap_or_default(), "1");
}

// @verifies LOCAL.DO.CORRUPTED_CHECKPOINT_IDS_FAIL_CLOSED
#[test]
fn do_rejects_malformed_checkpoint_ids_in_task_history() {
    let repo_root = unique_temp_dir("malformed-do-history-id");
    init_started_task(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["do", "first", "scope"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);

    let mut task = task_file(&repo_root, "1");
    task["do_history"][0]["id"] = Value::String("broken".to_string());
    write_task_file(&repo_root, "1", &task);

    let output = run_err_in_active_workspace(&repo_root, &["do", "second", "scope"]);
    assert!(output.contains("do checkpoint id must be a positive integer string"));
    assert!(output.contains("broken"));
}

// @verifies LOCAL.DO.CORRUPTED_CHECKPOINT_IDS_FAIL_CLOSED
#[test]
fn do_rejects_zero_checkpoint_ids_in_task_history() {
    let repo_root = unique_temp_dir("zero-do-history-id");
    init_started_task(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["do", "first", "scope"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);

    let mut task = task_file(&repo_root, "1");
    task["do_history"][0]["id"] = Value::String("0".to_string());
    write_task_file(&repo_root, "1", &task);

    let output = run_err_in_active_workspace(&repo_root, &["do", "second", "scope"]);
    assert!(output.contains("do checkpoint id must be a positive integer string"));
    assert!(output.contains("0"));
}

// @verifies LOCAL.TRY.CORRUPTED_TRY_IDS_FAIL_CLOSED
#[test]
fn try_rejects_malformed_active_try_node_ids() {
    let repo_root = unique_temp_dir("malformed-active-try-id");
    init_started_task(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["try", "alpha"]);

    let state_path = local_state_path(&repo_root, "task-1");
    let raw = std::fs::read_to_string(&state_path).expect("failed to read local runtime state");
    let mut state = raw
        .parse::<Value>()
        .expect("failed to parse local runtime state");
    state["node_id"] = Value::String("broken".to_string());
    std::fs::write(&state_path, state.to_string()).expect("failed to rewrite local runtime state");

    let output = run_err_in_active_workspace(&repo_root, &["try", "beta"]);
    assert!(output.contains("active try node id must be a positive integer string"));
    assert!(output.contains("broken"));
}

// @verifies LOCAL.TRY.RECORDS_EXPLICIT_PARENT_NODE_IDENTITY
#[test]
fn archived_tries_record_the_explicit_parent_node_they_branched_from() {
    let repo_root = unique_temp_dir("archived-try-parent-node");
    init_started_task(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["try", "root-alpha"]);
    run_ok_in_active_workspace(&repo_root, &["try", "root-beta"]);

    let root_alpha = archived_try_entry(&repo_root, "1", "1");
    assert_eq!(
        root_alpha["parent_node_id"].as_str().unwrap_or_default(),
        "task"
    );

    run_ok_in_active_workspace(&repo_root, &["do", "reset", "from", "root", "try"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);
    run_ok(&repo_root, &["task", "pause", "1"]);
    run_ok(&repo_root, &["task", "create", "second", "task"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok_in_active_workspace(&repo_root, &["do", "mainline", "scope"]);
    run_ok_in_active_workspace(&repo_root, &["try", "alpha"]);
    run_ok_in_active_workspace(&repo_root, &["try", "beta"]);
    run_ok_in_active_workspace(&repo_root, &["try", "gamma"]);

    let alpha = archived_try_entry(&repo_root, "2", "1");
    let beta = archived_try_entry(&repo_root, "2", "2");
    assert_eq!(alpha["parent_node_id"].as_str().unwrap_or_default(), "do:1");
    assert_eq!(beta["parent_node_id"].as_str().unwrap_or_default(), "try:1");
}

// @verifies LOCAL.TRY.CAN_BRANCH_FROM_DO_OR_TRY
#[test]
fn try_can_branch_from_the_current_do_or_another_try() {
    let repo_root = unique_temp_dir("try-branches-from-do-or-try");
    init_started_task(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["do", "mainline", "scope"]);
    run_ok_in_active_workspace(&repo_root, &["try", "alpha"]);

    let first_try_state = std::fs::read_to_string(local_state_path(&repo_root, "task-1"))
        .expect("failed to read local runtime state")
        .parse::<Value>()
        .expect("failed to parse local runtime state");
    assert_eq!(
        first_try_state["parent_node_id"]
            .as_str()
            .unwrap_or_default(),
        "do:1"
    );

    run_ok_in_active_workspace(&repo_root, &["try", "beta"]);
    let second_try_state = std::fs::read_to_string(local_state_path(&repo_root, "task-1"))
        .expect("failed to read local runtime state")
        .parse::<Value>()
        .expect("failed to parse local runtime state");
    assert_eq!(
        second_try_state["parent_node_id"]
            .as_str()
            .unwrap_or_default(),
        "try:1"
    );
}

// @verifies LOCAL.DO.CHECKPOINTS_FORM_THE_MAINLINE
#[test]
fn do_checkpoints_form_the_mainline_and_tries_stay_separate() {
    let repo_root = unique_temp_dir("do-mainline");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "first", "scope"]);
    run_ok_in(&task_home, &["done"]);
    run_ok_in(&task_home, &["do", "second", "scope"]);
    run_ok_in(&task_home, &["done"]);
    run_ok_in(&task_home, &["do", "third", "scope"]);
    run_ok_in(&task_home, &["try", "alpha"]);
    run_ok_in(&task_home, &["try", "beta"]);

    let task = task_file(&repo_root, "1");
    let do_history = task["do_history"]
        .as_array()
        .expect("do_history should be an array");
    let archived_tries = task["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array");
    assert_eq!(do_history.len(), 2);
    assert_eq!(do_history[0]["id"].as_str().unwrap_or_default(), "1");
    assert_eq!(
        do_history[0]["description"].as_str().unwrap_or_default(),
        "first scope"
    );
    assert_eq!(do_history[1]["id"].as_str().unwrap_or_default(), "2");
    assert_eq!(
        do_history[1]["description"].as_str().unwrap_or_default(),
        "second scope"
    );
    assert_eq!(archived_tries.len(), 1);
    assert_eq!(archived_tries[0]["id"].as_str().unwrap_or_default(), "1");

    let status = run_ok_in(&task_home, &["task", "status"]);
    assert!(status.contains("Mainline do history:"));
    assert!(status.contains("- do:1 first scope"));
    assert!(status.contains("- do:2 second scope"));
    assert!(status.contains("Archived tries:"));
    assert!(status.contains("- try:1 alpha parent=do:3"));
}

// @verifies LOCAL.DO.TITLE_IS_IMMUTABLE_WITHIN_OPEN_SCOPE
#[test]
fn active_do_keeps_its_original_scope_until_closed() {
    let repo_root = unique_temp_dir("do-title-immutable");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "first", "scope"]);
    let err = run_err_in(&task_home, &["do", "second", "scope"]);
    assert!(err.contains("workspace already has an active do"));

    let local_state = std::fs::read_to_string(local_state_path(&repo_root, "task-1"))
        .expect("failed to read local runtime state")
        .parse::<Value>()
        .expect("failed to parse local runtime state");
    assert_eq!(
        local_state["description"].as_str().unwrap_or_default(),
        "first scope"
    );
}

// @verifies LOCAL.TRY.ARCHIVED_TRIES_FORM_A_SINGLE_PARENT_TREE
#[test]
fn archived_tries_form_a_single_parent_tree() {
    let repo_root = unique_temp_dir("try-single-parent-tree");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "mainline", "scope"]);
    run_ok_in(&task_home, &["try", "alpha"]);
    run_ok_in(&task_home, &["try", "beta"]);
    run_ok_in(&task_home, &["try", "gamma"]);

    let task = task_file(&repo_root, "1");
    let archived_tries = task["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array");
    assert_eq!(archived_tries.len(), 2);
    for archived in archived_tries {
        let parent = archived["parent_node_id"].as_str().unwrap_or_default();
        assert!(!parent.is_empty());
        assert!(archived.get("parent_node_ids").is_none());
    }
    assert_eq!(
        archived_tries[0]["parent_node_id"]
            .as_str()
            .unwrap_or_default(),
        "do:1"
    );
    assert_eq!(
        archived_tries[1]["parent_node_id"]
            .as_str()
            .unwrap_or_default(),
        "try:1"
    );
}

// @verifies LOCAL.UNDO.DISPOSES_ONLY_THE_CURRENT_ACTIVE_DO
#[test]
fn undo_disposes_the_current_active_do_and_restores_the_origin_state() {
    let repo_root = unique_temp_dir("undo-disposes-current-do");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "completed", "scope"]);
    run_ok_in(&task_home, &["done"]);
    run_ok_in(&task_home, &["do", "active", "scope"]);
    std::fs::write(task_home.join("scratch.txt"), "undo me\n")
        .expect("failed to write scratch file");

    let output = run_ok_in(&task_home, &["undo"]);
    assert!(output.contains("Undid active do: 2"));
    assert!(output.contains("Recovered title: active scope"));
    assert!(
        !task_home.join("scratch.txt").exists(),
        "undo should restore the do origin state"
    );
    assert!(
        !local_state_path(&repo_root, "task-1").exists(),
        "undo should clear the active local state"
    );

    let task = task_file(&repo_root, "1");
    let do_history = task["do_history"]
        .as_array()
        .expect("do_history should be an array");
    assert_eq!(do_history.len(), 1);
    assert_eq!(do_history[0]["id"].as_str().unwrap_or_default(), "1");
    assert_eq!(
        do_history[0]["description"].as_str().unwrap_or_default(),
        "completed scope"
    );

    let redoable = task["redoable_undone_do"]
        .as_table()
        .expect("redoable_undone_do should be a table");
    assert_eq!(redoable["id"].as_str().unwrap_or_default(), "2");
    assert_eq!(
        redoable["description"].as_str().unwrap_or_default(),
        "active scope"
    );
}

// @verifies LOCAL.UNDO.KEEPS_ONE_REDOABLE_UNDONE_DO
#[test]
fn undo_keeps_exactly_one_redoable_undone_do_slot() {
    let repo_root = unique_temp_dir("undo-one-slot");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "first", "scope"]);
    run_ok_in(&task_home, &["undo"]);
    run_ok_in(&task_home, &["redo"]);
    run_ok_in(&task_home, &["undo"]);
    run_ok_in(&task_home, &["do", "second", "scope"]);
    run_ok_in(&task_home, &["undo"]);

    let task = task_file(&repo_root, "1");
    let redoable = task["redoable_undone_do"]
        .as_table()
        .expect("redoable_undone_do should be a table");
    assert_eq!(redoable["id"].as_str().unwrap_or_default(), "2");
    assert_eq!(
        redoable["description"].as_str().unwrap_or_default(),
        "second scope"
    );
}

// @verifies LOCAL.UNDO.REDOABLE_SLOT_RETAINS_THE_UNDONE_DO_METADATA
#[test]
fn undo_redoable_slot_retains_the_undone_do_metadata() {
    let repo_root = unique_temp_dir("undo-slot-metadata");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "metadata", "scope"]);
    std::fs::write(task_home.join("metadata.txt"), "recoverable\n")
        .expect("failed to write metadata file");
    run_ok_in(&task_home, &["undo"]);

    let task = task_file(&repo_root, "1");
    let redoable = task["redoable_undone_do"]
        .as_table()
        .expect("redoable_undone_do should be a table");
    assert_eq!(redoable["id"].as_str().unwrap_or_default(), "1");
    assert_eq!(
        redoable["description"].as_str().unwrap_or_default(),
        "metadata scope"
    );
    assert_eq!(redoable["workspace"].as_str().unwrap_or_default(), "task-1");
    assert!(!redoable["origin_commit_id"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(!redoable["change_id"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(!redoable["commit_id"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(!redoable["cleared_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
}

// @verifies LOCAL.UNDO.NEW_DO_OR_TRY_CLEARS_REDOABLE_UNDONE_DO
#[test]
fn starting_a_new_do_or_try_clears_the_redoable_undone_do_slot() {
    let repo_root = unique_temp_dir("undo-slot-cleared");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "recoverable", "scope"]);
    run_ok_in(&task_home, &["undo"]);
    run_ok_in(&task_home, &["do", "next", "scope"]);

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task.get("redoable_undone_do")
            .and_then(|value| value.get("id"))
            .and_then(Value::as_str)
            .unwrap_or_default(),
        ""
    );

    run_ok_in(&task_home, &["undo"]);
    run_ok_in(&task_home, &["try", "speculative"]);
    let task = task_file(&repo_root, "1");
    assert_eq!(
        task.get("redoable_undone_do")
            .and_then(|value| value.get("id"))
            .and_then(Value::as_str)
            .unwrap_or_default(),
        ""
    );
}

// @verifies LOCAL.REDO.RESTORES_THE_ONE_UNDONE_DO
#[test]
fn redo_restores_the_one_undone_do() {
    let repo_root = unique_temp_dir("redo");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "recover", "scope"]);
    std::fs::write(task_home.join("recover.txt"), "restore me\n")
        .expect("failed to write recover file");
    run_ok_in(&task_home, &["undo"]);

    let output = run_ok_in(&task_home, &["redo"]);
    assert!(output.contains("Redid undone do"));
    assert!(output.contains("Local intent: recover scope"));
    assert_eq!(
        std::fs::read_to_string(task_home.join("recover.txt"))
            .expect("failed to read recovered contents"),
        "restore me\n"
    );
    let local_state = std::fs::read_to_string(local_state_path(&repo_root, "task-1"))
        .expect("failed to read local runtime state")
        .parse::<Value>()
        .expect("failed to parse local runtime state");
    assert_eq!(local_state["node_id"].as_str().unwrap_or_default(), "1");
    assert_eq!(
        local_state["description"].as_str().unwrap_or_default(),
        "recover scope"
    );
    let task = task_file(&repo_root, "1");
    assert_eq!(
        task.get("redoable_undone_do")
            .and_then(|value| value.get("id"))
            .and_then(Value::as_str)
            .unwrap_or_default(),
        ""
    );
}

// @verifies LIFECYCLE.TASK_VIEW.TOP_LEVEL_STATUS_ALIASES_ACTIVE_TASK_STATUS
#[test]
fn top_level_status_aliases_task_status_for_the_active_task_workspace() {
    let repo_root = unique_temp_dir("top-level-status-alias");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let no_active_top_level = run_ok(&repo_root, &["status"]);
    let no_active_task_status = run_ok(&repo_root, &["task", "status"]);
    assert_eq!(no_active_top_level, no_active_task_status);

    run_ok(&repo_root, &["task", "create", "spec", "task"]);
    run_ok(&repo_root, &["task", "start", "1"]);
    let task_home = managed_workspace_path(&repo_root, "1");

    let active_top_level = run_ok_in(&task_home, &["status"]);
    let active_task_status = run_ok_in(&task_home, &["task", "status"]);
    assert_eq!(active_top_level, active_task_status);

    run_ok(&repo_root, &["task", "pause", "1"]);
    let paused_top_level = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["status"],
        &[(
            String::from("KIMURA_WORKSPACE_NAME"),
            String::from("task-1"),
        )],
    ));
    let paused_task_status = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["task", "status"],
        &[(
            String::from("KIMURA_WORKSPACE_NAME"),
            String::from("task-1"),
        )],
    ));
    assert_eq!(paused_top_level, paused_task_status);
}

// @verifies LIFECYCLE.TASK_VIEW.STATUS_SURFACES_CURRENT_EXECUTION_NODE
#[test]
fn task_status_surfaces_the_current_execution_node() {
    let repo_root = unique_temp_dir("status-current-node");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "mainline", "scope"]);
    let do_status = run_ok_in(&task_home, &["task", "status"]);
    assert!(do_status.contains("Current execution node:"));
    assert!(do_status.contains("- do:1 mainline scope"));

    run_ok_in(&task_home, &["try", "alpha"]);

    let status = run_ok_in(&task_home, &["task", "status"]);
    assert!(status.contains("Current execution node:"));
    assert!(status.contains("- try:1 alpha parent=do:1"));
}

// @verifies LIFECYCLE.TASK_VIEW.STATUS_LISTS_MAINLINE_DO_HISTORY
#[test]
fn task_status_lists_mainline_do_history() {
    let repo_root = unique_temp_dir("status-do-history");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "first", "scope"]);
    run_ok_in(&task_home, &["done"]);
    run_ok_in(&task_home, &["do", "second", "scope"]);
    run_ok_in(&task_home, &["done"]);

    let status = run_ok_in(&task_home, &["task", "status"]);
    assert!(status.contains("Mainline do history:"));
    assert!(status.contains("- do:1 first scope"));
    assert!(status.contains("- do:2 second scope"));
}

// @verifies LIFECYCLE.TASK_VIEW.STATUS_LISTS_ARCHIVED_TRIES_WITH_PARENT_POINTERS
#[test]
fn task_status_lists_archived_tries_with_parent_pointers() {
    let repo_root = unique_temp_dir("status-archived-tries");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "mainline", "scope"]);
    run_ok_in(&task_home, &["try", "alpha"]);
    run_ok_in(&task_home, &["try", "beta"]);
    run_ok_in(&task_home, &["try", "gamma"]);

    let status = run_ok_in(&task_home, &["task", "status"]);
    assert!(status.contains("Archived tries:"));
    assert!(status.contains("- try:1 alpha parent=do:1"));
    assert!(status.contains("- try:2 beta parent=try:1"));
}

// @verifies LIFECYCLE.TASK_VIEW.STATUS_SURFACES_REDOABLE_UNDONE_DO
#[test]
fn task_status_surfaces_the_one_redoable_undone_do() {
    let repo_root = unique_temp_dir("status-recoverable-undo");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in(&task_home, &["do", "recoverable", "scope"]);
    run_ok_in(&task_home, &["undo"]);

    let status = run_ok_in(&task_home, &["task", "status"]);
    assert!(status.contains("Redoable undone do:"));
    assert!(status.contains("- do:1 recoverable scope"));
}

// @verifies LIFECYCLE.TASK_VIEW.STATUS_READS_LOCAL_RUNTIME_STATE_WITHOUT_CREATING_IT
#[test]
fn task_status_does_not_create_local_runtime_dir_when_none_exists() {
    let repo_root = unique_temp_dir("status-read-only-local-runtime");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");
    let local_runtime_dir = repo_root.join(".kimura").join("runtime").join("local");
    if local_runtime_dir.exists() {
        std::fs::remove_dir_all(&local_runtime_dir)
            .expect("failed to remove preexisting local runtime dir");
    }

    let status = run_ok_in(&task_home, &["task", "status"]);
    assert!(status.contains("Workspace: task-1"));
    assert!(!local_runtime_dir.exists());
}

// @verifies LOCAL.DO.RENDERS_LIGHTWEIGHT_EXECUTION_HEADER
#[test]
fn do_renders_lightweight_execution_header_without_replaying_task_context() {
    let repo_root = unique_temp_dir("do-lightweight-header");
    init_started_task(&repo_root, "1");

    let mut task = task_file(&repo_root, "1");
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "description".to_string(),
        Value::String("Task-level description".to_string()),
    );
    root.insert(
        "planned_work".to_string(),
        Value::Array(vec![
            Value::String("touch parser".to_string()),
            Value::String("update tests".to_string()),
        ]),
    );
    let context = ensure_table(&mut task, "context");
    context.insert(
        "refs".to_string(),
        Value::Array(vec![
            Value::String("fixtures/task-overview.md".to_string()),
            Value::String("fixtures/local-execution.md".to_string()),
        ]),
    );
    context.insert(
        "guidance".to_string(),
        Value::Array(vec![
            Value::String("Prefer thin jj wrappers".to_string()),
            Value::String("Keep output machine-readable".to_string()),
        ]),
    );
    write_task_file(&repo_root, "1", &task);

    let output = run_ok_in_active_workspace(&repo_root, &["do", "refine", "execution", "header"]);
    assert!(output.contains("Current execution focus"));
    assert!(output.contains("Task: 1 spec task"));
    assert!(output.contains("Mode: do"));
    assert!(output.contains("Local intent: refine execution header"));
    assert!(output.contains("Current jj change: "));
    assert!(!output.contains("Task description:"));
    assert!(!output.contains("Planned work:"));
    assert!(!output.contains("Context refs:"));
    assert!(!output.contains("Context guidance:"));
}

// @verifies LOCAL.DO.PROJECTS_INTENT_INTO_JJ_DESCRIPTION
#[test]
fn first_do_projects_its_intent_into_the_current_jj_change_description() {
    let repo_root = unique_temp_dir("do-jj-description");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["do", "refine", "auth", "boundary"]);

    assert_eq!(
        run_jj_ok_in(
            &task_home,
            &["log", "-r", "@", "--no-graph", "-T", "description"]
        )
        .trim(),
        "refine auth boundary"
    );
}

// @verifies LOCAL.TRY.RENDERS_LIGHTWEIGHT_EXECUTION_HEADER
#[test]
fn try_renders_lightweight_execution_header_without_replaying_task_context() {
    let repo_root = unique_temp_dir("try-lightweight-header");
    init_started_task(&repo_root, "1");

    let mut task = task_file(&repo_root, "1");
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "description".to_string(),
        Value::String("Task-level description".to_string()),
    );
    root.insert(
        "planned_work".to_string(),
        Value::Array(vec![
            Value::String("touch parser".to_string()),
            Value::String("update tests".to_string()),
        ]),
    );
    let context = ensure_table(&mut task, "context");
    context.insert(
        "refs".to_string(),
        Value::Array(vec![
            Value::String("fixtures/task-overview.md".to_string()),
            Value::String("fixtures/local-execution.md".to_string()),
        ]),
    );
    context.insert(
        "guidance".to_string(),
        Value::Array(vec![
            Value::String("Prefer thin jj wrappers".to_string()),
            Value::String("Keep output machine-readable".to_string()),
        ]),
    );
    write_task_file(&repo_root, "1", &task);

    let output = run_ok_in_active_workspace(&repo_root, &["try", "branch", "auth", "idea"]);
    assert!(output.contains("Current execution focus"));
    assert!(output.contains("Task: 1 spec task"));
    assert!(output.contains("Mode: try"));
    assert!(output.contains("Local intent: branch auth idea"));
    assert!(output.contains("Current jj change: "));
    assert!(!output.contains("Task description:"));
    assert!(!output.contains("Planned work:"));
    assert!(!output.contains("Context refs:"));
    assert!(!output.contains("Context guidance:"));
}

// @verifies LIFECYCLE.TASK_START.NON_HOME_WORKSPACE_CREATES_DEDICATED_TASK_HOME
#[test]
fn task_start_from_unbound_jj_workspace_creates_dedicated_task_home() {
    let repo_root = unique_temp_dir("workspace-binding");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = std::process::Command::new("jj")
        .current_dir(&repo_root)
        .args(["workspace", "add", "sibling"])
        .output()
        .expect("failed to add jj workspace");
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );

    let create_output = run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);
    assert!(create_output.contains("Created task 2: workspace two"));

    let start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    assert!(start_output.contains("Started task 2 in workspace task-2"));
    assert!(start_output.contains("Workspace root:"));
    assert!(start_output.contains("Session credential path:"));
    assert!(start_output.contains("Workspace: task-2"));

    let task_home = managed_workspace_path(&repo_root, "2");
    assert!(task_home.exists());

    let home_status = run_ok_in(&task_home, &["task", "status"]);
    assert!(home_status.contains("Workspace: task-2"));
    assert!(home_status.contains("Active task: 2"));

    let task_two = task_file(&repo_root, "2");
    assert_eq!(
        task_two["jj"]["workspace"].as_str().unwrap_or_default(),
        "task-2"
    );
}

// @verifies TASK_WORKSPACE.PATH.MANAGED_TASK_WORKSPACES_LIVE_IN_REPO_LOCAL_ROOT
#[test]
fn managed_task_workspaces_live_under_repo_local_kimura_workspaces_root() {
    let repo_root = unique_temp_dir("managed-workspace-root");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);

    let start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    let rendered_workspace_root = PathBuf::from(
        start_output
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{start_output}")),
    );

    assert_eq!(
        normalized_path_string(&rendered_workspace_root),
        normalized_path_string(&repo_root.join(".kimura-workspaces").join("task-2"))
    );
}

// @verifies TASK_WORKSPACE.PATH.MANAGED_WORKSPACE_PATH_FOLLOWS_TASK_WORKSPACE_NAME
#[test]
fn explicit_task_workspace_name_drives_managed_workspace_path() {
    let repo_root = unique_temp_dir("explicit-workspace-name-path");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );

    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);
    let mut task = task_file(&repo_root, "2");
    let jj = ensure_table(&mut task, "jj");
    jj.insert(
        "workspace".to_string(),
        Value::String("review-lane".to_string()),
    );
    clear_repo_control_plane_permission_friction_for_test(&repo_root);
    std::fs::write(
        repo_root.join(".kimura").join("tasks").join("2.toml"),
        task.to_string(),
    )
    .expect("failed to seed task workspace fixture");

    let start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    assert!(start_output.contains("Started task 2 in workspace review-lane"));

    let rendered_workspace_root = PathBuf::from(
        start_output
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{start_output}")),
    );

    let expected_workspace_root = repo_root.join(".kimura-workspaces").join("review-lane");
    assert_eq!(
        normalized_path_string(&rendered_workspace_root),
        normalized_path_string(&expected_workspace_root)
    );
    assert!(expected_workspace_root.exists());

    let status_output = run_ok_in(&expected_workspace_root, &["task", "status"]);
    assert!(status_output.contains("Workspace: review-lane"));
    assert!(status_output.contains("Active task: 2"));
}

// @verifies LIFECYCLE.TASK_START.REUSES_EXISTING_TASK_HOME
#[test]
fn task_start_reuses_existing_task_home_instead_of_rebinding_current_workspace() {
    let repo_root = unique_temp_dir("workspace-rebind-exclusive");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "default", "workspace"]);

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );

    let task_one_home = managed_workspace_path(&repo_root, "1");
    let start_output = run_ok_in(&sibling, &["task", "start", "1"]);
    assert!(start_output.contains("Started task 1 in workspace task-1"));
    assert!(start_output.contains("Workspace root:"));
    assert!(start_output.contains("Session credential path:"));
    let rendered_workspace_root = PathBuf::from(
        start_output
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{start_output}")),
    );
    assert_eq!(
        normalized_path_string(&rendered_workspace_root),
        normalized_path_string(&task_one_home)
    );

    let task_status = run_ok_in(&task_one_home, &["task", "status"]);
    assert!(task_status.contains("Workspace: task-1"));
    assert!(task_status.contains("Active task: 1"));

    let sibling_status = run_ok_in(&sibling, &["task", "status"]);
    assert!(sibling_status.contains("No active kimura task for workspace: sibling"));

    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "task-1")),
        "1"
    );
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "sibling")),
        ""
    );

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["jj"]["workspace"].as_str().unwrap_or_default(),
        "task-1"
    );
}

// @verifies LIFECYCLE.TASK_START.FAILED_SESSION_SETUP_DOES_NOT_PUBLISH_ACTIVE_STATE
#[test]
fn task_start_failure_before_session_setup_does_not_publish_active_state() {
    let repo_root = unique_temp_dir("start-failed-session-setup");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );

    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);
    let output = run_err_in_with_owned_env(
        &sibling,
        &["task", "start", "2"],
        &blocked_state_home_env(&repo_root, "start"),
    );
    assert!(
        output.contains("failed"),
        "expected failing start output, got:\n{output}"
    );

    let task = task_file(&repo_root, "2");
    assert_eq!(
        task.get("jj")
            .and_then(|jj| jj.get("workspace"))
            .and_then(Value::as_str)
            .unwrap_or_default(),
        ""
    );
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "task-2")),
        ""
    );

    let task_home = managed_workspace_path(&repo_root, "2");
    assert!(task_home.exists());
    assert_eq!(
        run_ok_in(&task_home, &["task", "status"]).trim(),
        "No active kimura task for workspace: task-2"
    );
}

// @verifies LIFECYCLE.TASK_START.EMITS_EXECUTION_BRIEF_WITH_TASK_CONTEXT
#[test]
fn task_start_emits_execution_brief_with_task_context() {
    let repo_root = unique_temp_dir("start-execution-brief");
    init_started_task(&repo_root, "1");

    let mut task = task_file(&repo_root, "1");
    {
        let root = task
            .as_table_mut()
            .expect("task root should be a TOML table");
        root.insert(
            "description".to_string(),
            Value::String("Implement the self-hosting start brief".to_string()),
        );
        root.insert(
            "planned_work".to_string(),
            Value::Array(vec![
                Value::String("wire start output".to_string()),
                Value::String("prove it directly".to_string()),
            ]),
        );
    }
    let context = ensure_table(&mut task, "context");
    context.insert(
        "refs".to_string(),
        Value::Array(vec![
            Value::String("specs/bootstrap_and_tasks.rs".to_string()),
            Value::String("src/cli/src/render/task.rs".to_string()),
        ]),
    );
    context.insert(
        "guidance".to_string(),
        Value::Array(vec![
            Value::String("Keep the start surface human-readable".to_string()),
            Value::String("Do not hide the jj binding".to_string()),
        ]),
    );
    {
        let root = task
            .as_table_mut()
            .expect("task root should be a TOML table");
        root.insert(
            "acceptance".to_string(),
            Value::Array(vec![
                Value::Table(Map::from_iter([
                    ("id".to_string(), Value::String("check".to_string())),
                    ("type".to_string(), Value::String("check".to_string())),
                    (
                        "description".to_string(),
                        Value::String("clippy stays green".to_string()),
                    ),
                    (
                        "command".to_string(),
                        Value::String("scripts/verify-rust-clippy.sh".to_string()),
                    ),
                    ("status".to_string(), Value::String("pending".to_string())),
                ])),
                Value::Table(Map::from_iter([
                    ("id".to_string(), Value::String("review".to_string())),
                    ("type".to_string(), Value::String("review".to_string())),
                    (
                        "description".to_string(),
                        Value::String("human review required".to_string()),
                    ),
                    (
                        "reviewer_profile".to_string(),
                        Value::String("maintainer".to_string()),
                    ),
                    ("status".to_string(), Value::String("pending".to_string())),
                ])),
            ]),
        );
    }
    write_task_file(&repo_root, "1", &task);

    let output = run_ok(&repo_root, &["task", "start", "1"]);
    assert!(output.contains("Execution brief"));
    assert!(output.contains("Task: 1 spec task"));
    assert!(output.contains("Description:"));
    assert!(output.contains("- Implement the self-hosting start brief"));
    assert!(output.contains("Planned work:"));
    assert!(output.contains("- wire start output"));
    assert!(output.contains("- prove it directly"));
    assert!(output.contains("Context refs:"));
    assert!(output.contains("- specs/bootstrap_and_tasks.rs"));
    assert!(output.contains("- src/cli/src/render/task.rs"));
    assert!(output.contains("Context guidance:"));
    assert!(output.contains("- Keep the start surface human-readable"));
    assert!(output.contains("- Do not hide the jj binding"));
    assert!(output.contains("Acceptance contract:"));
    assert!(output.contains(
        "- [check] check: clippy stays green command=scripts/verify-rust-clippy.sh status=pending"
    ));
    assert!(output
        .contains("- [review] review: human review required reviewer=maintainer status=pending"));
    assert!(output.contains("Workspace: task-1"));
    assert!(output.contains("Change: "));
}

// @verifies TASK_WORKSPACE.CREDENTIALS.AUTO_RESOLVE_FROM_USER_LOCAL_STATE
#[test]
fn do_auto_resolves_current_session_authority_from_xdg_state() {
    let repo_root = unique_temp_dir("do-auto-resolves-session");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    let output = run_ok_in_with_owned_env(
        &task_home,
        &["do", "auto", "resolved"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    );
    assert!(output.contains("Started active do"));
    assert!(output.contains("Current execution focus"));
}

// @verifies TASK_WORKSPACE.CREDENTIALS.LAUNCHED_CONTEXT_RESOLVES_WORKSPACE_ROOT_WITHOUT_JJ_DISCOVERY
#[test]
fn do_uses_launched_task_workspace_root_when_jj_workspace_discovery_fails() {
    let repo_root = unique_temp_dir("do-launched-workspace-root");
    init_started_task(&repo_root, "1");
    let (task_home, mut env) = bind_task_to_managed_home(&repo_root, "1");

    let fake_bin = repo_root.join("fake-jj-bin");
    std::fs::create_dir_all(&fake_bin).expect("failed to create fake jj bin dir");
    let fake_jj = fake_bin.join("jj");
    let real_jj = real_jj_binary();
    write_executable_script(
        &fake_jj,
        &format!(
            "#!/bin/sh\nif [ \"$1\" = \"workspace\" ] && [ \"$2\" = \"list\" ]; then\n  echo 'forced workspace list failure' >&2\n  exit 1\nfi\nexec \"{}\" \"$@\"\n",
            real_jj
        ),
    );

    env.push(("KIMURA_WORKSPACE_NAME".to_string(), "task-1".to_string()));
    env.push((
        "KIMURA_TASK_WORKSPACE_ROOT".to_string(),
        task_home.display().to_string(),
    ));
    env.push((
        "PATH".to_string(),
        format!(
            "{}:{}",
            fake_bin.display(),
            std::env::var("PATH").unwrap_or_default()
        ),
    ));

    let output = run_ok_in_with_owned_env(&task_home, &["do", "launched", "context"], &env);
    assert!(output.contains("Started active do"));
    assert!(output.contains("Local intent: launched context"));
}

// @verifies TASK_WORKSPACE.CREDENTIALS.WORKSPACE_DISCOVERY_FAILURE_FAILS_CLOSED
#[test]
fn do_fails_closed_when_workspace_name_discovery_fails() {
    let repo_root = unique_temp_dir("do-workspace-name-discovery-fails-closed");
    init_started_task(&repo_root, "1");
    let task_home = active_workspace_root(&repo_root);

    let fake_bin = repo_root.join("fake-jj-bin-discovery-fails");
    std::fs::create_dir_all(&fake_bin).expect("failed to create fake jj bin dir");
    let fake_jj = fake_bin.join("jj");
    let real_jj = real_jj_binary();
    write_executable_script(
        &fake_jj,
        &format!(
            "#!/bin/sh\nif [ \"$1\" = \"workspace\" ] && [ \"$2\" = \"list\" ]; then\n  echo 'forced workspace list failure' >&2\n  exit 1\nfi\nexec \"{}\" \"$@\"\n",
            real_jj
        ),
    );

    let output = run_err_in_with_owned_env(
        &task_home,
        &["do", "discovery", "fails"],
        &[(
            "PATH".to_string(),
            format!(
                "{}:{}",
                fake_bin.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )],
    );
    assert!(
        output.contains("could not determine current jj workspace name")
            || output.contains("jj workspace list")
    );
}

// @verifies TASK_WORKSPACE.CREDENTIALS.PARTIAL_LAUNCHED_WORKSPACE_BINDING_FAILS_CLOSED
#[test]
fn do_rejects_partial_launched_workspace_binding_env() {
    let repo_root = unique_temp_dir("do-partial-launched-workspace-binding");
    init_started_task(&repo_root, "1");
    let task_home = active_workspace_root(&repo_root);

    let output = run_err_in_with_owned_env(
        &task_home,
        &["do", "partial", "workspace", "binding"],
        &[("KIMURA_WORKSPACE_NAME".to_string(), "task-1".to_string())],
    );
    assert!(output.contains("invalid launched workspace binding"));
    assert!(output.contains("missing KIMURA_TASK_WORKSPACE_ROOT"));
}

// @verifies LOCAL.DO.CHECKPOINT_IDS_ARE_MONOTONIC_PER_TASK
#[test]
fn do_checkpoint_ids_are_monotonic_per_task() {
    let repo_root = unique_temp_dir("do-checkpoint-ids");
    init_started_task(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["do", "first", "scope"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);
    run_ok_in_active_workspace(&repo_root, &["do", "second", "scope"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);

    let task_one = task_file(&repo_root, "1");
    let history = task_one["do_history"]
        .as_array()
        .expect("do_history should be an array");
    assert_eq!(history[0]["id"].as_str().unwrap_or_default(), "1");
    assert_eq!(history[1]["id"].as_str().unwrap_or_default(), "2");

    run_ok(&repo_root, &["task", "create", "second", "task", "--root"]);
    run_ok(&repo_root, &["task", "pause", "1"]);
    write_workspace_task_id(&repo_root, "default", "");
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok_in_active_workspace(&repo_root, &["do", "fresh", "scope"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);

    let task_two = task_file(&repo_root, "2");
    let history = task_two["do_history"]
        .as_array()
        .expect("do_history should be an array");
    assert_eq!(history[0]["id"].as_str().unwrap_or_default(), "1");
}

// @verifies TASK_WORKSPACE.CREDENTIALS.ACTIVE_AUTHORITY_STATE_LIVES_IN_USER_LOCAL_XDG_STATE
#[test]
fn task_workspace_authority_artifacts_live_in_user_local_xdg_state() {
    let repo_root = unique_temp_dir("task-workspace-authority-in-xdg");
    init_started_task(&repo_root, "1");

    let start_output = run_ok(&repo_root, &["task", "start", "1"]);
    let session_credential_path = PathBuf::from(session_credential_path(&start_output));
    let active_lease_path = active_task_workspace_lease_path(&repo_root);

    assert!(session_credential_path.starts_with(signoff_state_home(&repo_root)));
    assert!(active_lease_path.starts_with(signoff_state_home(&repo_root)));
    assert!(!session_credential_path.starts_with(repo_root.join(".kimura")));
    assert!(!active_lease_path.starts_with(repo_root.join(".kimura")));
    assert!(session_credential_path.exists());
    assert!(active_lease_path.exists());
    #[cfg(unix)]
    {
        assert_eq!(
            std::fs::metadata(&session_credential_path)
                .expect("session credential metadata")
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::metadata(&active_lease_path)
                .expect("active lease metadata")
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
}

// @verifies TASK_WORKSPACE.CREDENTIALS.DISTINCT_FROM_TASK_APPROVAL_SECRET
#[test]
fn task_workspace_session_authority_is_distinct_from_task_approval_secret() {
    let repo_root = unique_temp_dir("task-workspace-vs-task-approval-secret");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    let start_output = run_ok(&repo_root, &["task", "start", "1"]);
    let session_credential_path = PathBuf::from(session_credential_path(&start_output));
    let review_secret_path = signoff_secret_path(&repo_root);
    write_secret(&repo_root, "signoff-secret\n");

    assert!(session_credential_path.exists());
    assert!(review_secret_path.exists());
    assert_ne!(session_credential_path, review_secret_path);

    let output = run_ok_in_with_owned_env(
        &task_home,
        &["do", "ordinary", "authority"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    );
    assert!(output.contains("Started active do"));
    run_ok_in(&task_home, &["undo"]);

    let approval_only_state_home = unique_temp_dir("approval-only-state-home");
    let approval_only_secret = approval_only_state_home
        .join("kimura")
        .join("signoff-secret");
    std::fs::create_dir_all(
        approval_only_secret
            .parent()
            .expect("approval secret should have parent dir"),
    )
    .expect("failed to create approval-only XDG state root");
    std::fs::write(&approval_only_secret, "signoff-secret\n")
        .expect("failed to write approval-only signoff secret");

    let approval_only = run_err_in_with_owned_env(
        &task_home,
        &["try", "approval", "is", "not", "execution"],
        &[
            ("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new()),
            (
                "XDG_STATE_HOME".to_string(),
                approval_only_state_home.display().to_string(),
            ),
        ],
    );
    assert!(
        approval_only.contains("workspace requires an active task-workspace session credential")
    );
}

// @verifies LOCAL.DONE.RECORDS_DURABLE_CHECKPOINT
#[test]
fn done_records_durable_checkpoint_and_keeps_task_open() {
    let repo_root = unique_temp_dir("done-checkpoint");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    run_ok_in_active_workspace(&repo_root, &["do", "checkpoint", "contract"]);
    write_file(&repo_root, "checkpoint.txt", "checkpointed\n");
    let completed_do_change_id = current_jj_change_id_in(&task_home);

    let done_output = run_ok_in_active_workspace(&repo_root, &["done"]);
    assert!(done_output.contains("Closed active do"));
    assert!(done_output.contains("Recorded do checkpoint"));
    assert!(done_output.contains("Description: checkpoint contract"));

    let task = task_file(&repo_root, "1");
    let history = task["do_history"]
        .as_array()
        .expect("do_history should be an array");
    assert_eq!(history.len(), 1);
    let checkpoint = history[0]
        .as_table()
        .expect("checkpoint entry should be a table");
    assert_eq!(
        checkpoint["description"].as_str().unwrap_or_default(),
        "checkpoint contract"
    );
    assert_eq!(
        checkpoint["workspace"].as_str().unwrap_or_default(),
        "task-1"
    );
    assert_eq!(
        checkpoint["change_id"].as_str().unwrap_or_default(),
        completed_do_change_id
    );
    assert!(!checkpoint["recorded_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert_ne!(task_change_id(&repo_root, "1"), completed_do_change_id);

    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "task-1")),
        "1"
    );
    let reopened_do = run_ok_in_active_workspace(&repo_root, &["do", "second", "checkpoint"]);
    assert!(reopened_do.contains("Started active do"));
    assert!(reopened_do.contains("Current execution focus"));

    let task_show = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(task_show.contains("Do checkpoints: 1"));
    assert!(task_show.contains("Latest do checkpoint:"));
    assert!(task_show.contains("- description: checkpoint contract"));

    run_ok_in_active_workspace(&repo_root, &["done"]);
}

// @verifies LOCAL.DONE.PRESERVES_TASK_WORKSPACE_LEASE
#[test]
fn done_preserves_task_workspace_authority_for_follow_on_work() {
    let repo_root = unique_temp_dir("done-preserves-task-workspace-authority");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    let credential_path =
        session_credential_for_workspace(&repo_root).expect("expected active session credential");
    run_ok_in_active_workspace(&repo_root, &["do", "checkpoint", "contract"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);

    assert!(
        credential_path.exists(),
        "done should preserve the active task-workspace credential"
    );
    let active_lease_path = active_task_workspace_lease_path(&repo_root);
    assert!(
        active_lease_path.exists(),
        "done should preserve the surrounding active task-workspace lease"
    );
    let active_lease = std::fs::read_to_string(&active_lease_path).unwrap_or_else(|err| {
        panic!(
            "failed to read active task-workspace lease {}: {err}",
            active_lease_path.display()
        )
    });
    let active_lease: JsonValue = serde_json::from_str(&active_lease).unwrap_or_else(|err| {
        panic!(
            "failed to parse active task-workspace lease {}: {err}",
            active_lease_path.display()
        )
    });
    assert_eq!(active_lease["task_id"].as_str().unwrap_or_default(), "1");
    assert_eq!(
        active_lease["workspace"].as_str().unwrap_or_default(),
        "task-1"
    );
    assert!(
        !execution_authorization_path(&repo_root, "task-1").exists(),
        "done should clear only the active local authorization"
    );
    let reopened = run_ok_in_with_owned_env(
        &task_home,
        &["do", "second", "checkpoint"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    );
    assert!(reopened.contains("Started active do"));
    assert!(reopened.contains("Current execution focus"));
}

// @verifies LOCAL.DONE.ADVANCES_TASK_WORKSPACE_BASELINE
#[test]
fn done_advances_task_workspace_baseline_before_watcher_friction_resumes() {
    let repo_root = unique_temp_dir("done-advances-task-workspace-baseline");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    std::fs::write(task_home.join("protected.txt"), "base\n")
        .expect("failed to write protected baseline");
    establish_jj_baseline_in(&task_home, &["protected.txt"]);

    run_ok_in_active_workspace(&repo_root, &["do", "checkpoint", "baseline"]);
    let _watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);

    std::fs::write(task_home.join("protected.txt"), "checkpointed\n")
        .expect("failed to write checkpointed protected content");
    run_ok_in_active_workspace(&repo_root, &["done"]);

    wait_until(
        "completed do content to remain durable after done",
        std::time::Duration::from_secs(5),
        || {
            std::fs::read_to_string(task_home.join("protected.txt"))
                .ok()
                .as_deref()
                == Some("checkpointed\n")
        },
    );
    assert_eq!(
        std::fs::read_to_string(task_home.join("protected.txt"))
            .expect("failed to read protected.txt after done"),
        "checkpointed\n"
    );
    assert_eq!(
        task_change_id(&repo_root, "1"),
        current_jj_change_id_in(&task_home)
    );

    std::fs::write(task_home.join("protected.txt"), "unauthorized after done\n")
        .expect("failed to write unauthorized post-done content");
    wait_until(
        "watcher to restore unauthorized post-done drift to the completed do baseline",
        std::time::Duration::from_secs(5),
        || {
            std::fs::read_to_string(task_home.join("protected.txt"))
                .ok()
                .as_deref()
                == Some("checkpointed\n")
        },
    );
    assert_eq!(
        std::fs::read_to_string(task_home.join("protected.txt"))
            .expect("failed to read restored protected.txt"),
        "checkpointed\n"
    );
}

// @verifies LOCAL.DONE.REQUIRES_VALID_SIGNED_AUTHORIZATION
#[test]
fn done_requires_valid_signed_authorization() {
    let repo_root = unique_temp_dir("done-requires-valid-signed-authorization");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "signed", "lease"]);

    let mut authorization =
        std::fs::read_to_string(execution_authorization_path(&repo_root, "task-1"))
            .expect("failed to read active local execution authorization state")
            .parse::<Value>()
            .expect("failed to parse active local execution authorization state");
    let authorization_table = authorization
        .as_table_mut()
        .expect("authorization state should be a TOML table");
    authorization_table.insert(
        "signature".to_string(),
        Value::String("tampered-signature".to_string()),
    );
    write_execution_authorization_value(&repo_root, "task-1", &authorization);

    let output = run_err_in_active_workspace(&repo_root, &["done"]);
    assert!(output.contains("active task-workspace authorization state is invalid: task-1"));
}

fn foreign_session_env(
    repo_root: &std::path::Path,
    task_home: &std::path::Path,
    authority: &str,
) -> Vec<(String, String)> {
    vec![
        (
            "KIMURA_SESSION_ID".to_string(),
            "foreign-session".to_string(),
        ),
        ("KIMURA_WORKSPACE_NAME".to_string(), "task-1".to_string()),
        ("KIMURA_TASK_ID".to_string(), "1".to_string()),
        (
            "KIMURA_REPO_ROOT".to_string(),
            repo_root.display().to_string(),
        ),
        (
            "KIMURA_TASK_WORKSPACE_ROOT".to_string(),
            task_home.display().to_string(),
        ),
        (
            "KIMURA_WORKFLOW_AUTHORITY".to_string(),
            authority.to_string(),
        ),
    ]
}

fn signed_privileged_foreign_session_env(
    repo_root: &std::path::Path,
    task_home: &std::path::Path,
) -> Vec<(String, String)> {
    let mut env = foreign_session_env(repo_root, task_home, "privileged");
    env.extend(
        kimura::test_support::signed_privileged_workflow_authority_env(
            &signoff_state_home(repo_root).join("kimura"),
            repo_root,
            "task-1",
            task_home,
            "1",
            "foreign-session",
        ),
    );
    env
}

// @verifies LOCAL.DONE.PRIVILEGED_FOREIGN_SESSION_CAN_CLOSE_ACTIVE_DO
#[test]
fn privileged_foreign_session_can_close_an_active_do() {
    let repo_root = unique_temp_dir("done-privileged-foreign-closeout");
    init_started_task(&repo_root, "1");
    let task_home = active_workspace_root(&repo_root);

    run_ok_in_active_workspace(&repo_root, &["do", "foreign", "closeout"]);

    let output = run_ok_in_with_owned_env(
        &task_home,
        &["done"],
        &signed_privileged_foreign_session_env(&repo_root, &task_home),
    );
    assert!(output.contains("Closed active do"));
    assert!(output.contains("Recorded do checkpoint"));
    assert!(!local_state_path(&repo_root, "task-1").exists());
    assert!(!execution_authorization_path(&repo_root, "task-1").exists());

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["do_history"]
            .as_array()
            .expect("do_history should be an array")
            .len(),
        1
    );
}

// @verifies LOCAL.DONE.MALFORMED_PRIVILEGED_FOREIGN_CLOSEOUT_FAILS_CLOSED
#[test]
fn malformed_privileged_foreign_session_closeout_fails_closed() {
    let repo_root = unique_temp_dir("done-malformed-privileged-foreign-closeout");
    init_started_task(&repo_root, "1");
    let task_home = active_workspace_root(&repo_root);

    run_ok_in_active_workspace(&repo_root, &["do", "foreign", "closeout"]);

    let mut env = signed_privileged_foreign_session_env(&repo_root, &task_home);
    env.retain(|(key, _)| key != "KIMURA_WORKFLOW_AUTHORITY_SIGNATURE");

    let output = run_err_in_with_owned_env(&task_home, &["done"], &env);
    assert!(output.contains("missing KIMURA_WORKFLOW_AUTHORITY_SIGNATURE"));
    assert!(local_state_path(&repo_root, "task-1").exists());
    assert!(execution_authorization_path(&repo_root, "task-1").exists());

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task.get("do_history")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or_default(),
        0
    );
}

// @verifies LOCAL.DONE.REJECTS_ORDINARY_FOREIGN_SESSION_CLOSEOUT
#[test]
fn ordinary_foreign_session_cannot_close_an_active_do() {
    let repo_root = unique_temp_dir("done-ordinary-foreign-closeout");
    init_started_task(&repo_root, "1");
    let task_home = active_workspace_root(&repo_root);

    run_ok_in_active_workspace(&repo_root, &["do", "foreign", "closeout"]);

    let output = run_err_in_with_owned_env(
        &task_home,
        &["done"],
        &foreign_session_env(&repo_root, &task_home, "ordinary"),
    );
    assert!(output.contains(
        "task-workspace session credential does not match workspace/task context: task-1"
    ));
    assert!(local_state_path(&repo_root, "task-1").exists());
    assert!(execution_authorization_path(&repo_root, "task-1").exists());

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task.get("do_history")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or_default(),
        0
    );
}

// @verifies LOCAL.DO.REQUIRES_ACTIVE_SESSION_CREDENTIAL
#[test]
fn do_requires_active_session_credential() {
    let repo_root = unique_temp_dir("do-requires-session-credential");
    init_started_task(&repo_root, "1");
    let task_home = active_workspace_root(&repo_root);

    let output = run_err_in_with_owned_env(
        &task_home,
        &["do", "missing", "credential"],
        &[
            ("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new()),
            (
                "XDG_STATE_HOME".to_string(),
                unique_temp_dir("missing-session-state-home")
                    .display()
                    .to_string(),
            ),
        ],
    );
    assert!(output.contains("workspace requires an active task-workspace session credential"));
}

// @verifies LOCAL.TRY.REQUIRES_ACTIVE_SESSION_CREDENTIAL
#[test]
fn try_requires_active_session_credential() {
    let repo_root = unique_temp_dir("try-requires-session-credential");
    init_started_task(&repo_root, "1");
    let task_home = active_workspace_root(&repo_root);

    let output = run_err_in_with_owned_env(
        &task_home,
        &["try", "missing", "credential"],
        &[
            ("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new()),
            (
                "XDG_STATE_HOME".to_string(),
                unique_temp_dir("missing-try-session-state-home")
                    .display()
                    .to_string(),
            ),
        ],
    );
    assert!(output.contains("workspace requires an active task-workspace session credential"));
}

// @verifies TASK_WORKSPACE.CREDENTIALS.BIND_TO_TASK_WORKSPACE_SCOPE
#[test]
fn do_rejects_session_credentials_from_other_task_workspaces_or_repos() {
    let repo_root = unique_temp_dir("credential-scope");
    init_started_task(&repo_root, "1");
    let task_one_home = active_workspace_root(&repo_root);

    let _ = run_ok(&repo_root, &["task", "start", "1"]);

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);
    let sibling_start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    let sibling_credential_path = sibling_start_output
        .lines()
        .find_map(|line| line.strip_prefix("Session credential path: "))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| {
            panic!("missing session credential path in sibling output:\n{sibling_start_output}")
        });
    let copied_sibling_credential_path = repo_root.join("copied-sibling-credential.json");
    std::fs::copy(&sibling_credential_path, &copied_sibling_credential_path)
        .expect("failed to copy sibling credential for mismatch test");
    let default_credential_path = session_credential_for_workspace(&task_one_home)
        .expect("expected current task 1 session credential")
        .display()
        .to_string();

    let wrong_workspace = run_err_in_with_owned_env(
        &task_one_home,
        &["do", "wrong", "workspace", "credential"],
        &[(
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            copied_sibling_credential_path.display().to_string(),
        )],
    );
    assert!(wrong_workspace.contains(
        "task-workspace session credential does not match workspace/task context: task-1"
    ));

    let other_repo = unique_temp_dir("credential-scope-other-repo");
    init_started_task(&other_repo, "1");
    let other_task_home = active_workspace_root(&other_repo);
    let wrong_repo = run_err_in_with_owned_env(
        &other_task_home,
        &["do", "wrong", "repo", "credential"],
        &[
            (
                "XDG_STATE_HOME".to_string(),
                signoff_state_home(&repo_root).display().to_string(),
            ),
            (
                "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
                default_credential_path,
            ),
        ],
    );
    assert!(wrong_repo.contains(
        "task-workspace session credential does not match workspace/task context: task-1"
    ));
}

// @verifies LIFECYCLE.TASK_PAUSE.RELEASES_LEASE_AND_RETAINS_WORKSPACE
#[test]
fn task_pause_releases_task_workspace_lease_and_keeps_workspace_home() {
    let repo_root = unique_temp_dir("task-pause-retains-workspace");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);
    let start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    let workspace_root = managed_workspace_path(&repo_root, "2");
    let rendered_workspace_root = PathBuf::from(
        start_output
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{start_output}")),
    );
    assert_eq!(
        normalized_path_string(&workspace_root),
        normalized_path_string(&rendered_workspace_root)
    );

    let pause_output = run_ok_in(&workspace_root, &["task", "pause", "2"]);
    assert!(pause_output.contains("Paused task 2 in workspace task-2"));
    assert!(workspace_root.exists());
    assert!(workspace_paused(&repo_root, "task-2"));
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "task-2")),
        "2"
    );
    assert!(
        !execution_authorization_path(&repo_root, "task-2").exists(),
        "pause should release the active local authorization lease"
    );
}

// @verifies WATCH.PAUSE_REQUIRES_CURRENT_SESSION_CREDENTIAL
#[test]
fn task_pause_requires_the_current_session_credential() {
    let repo_root = unique_temp_dir("task-pause-requires-current-credential");
    init_started_task(&repo_root, "1");

    let output = run_err_with_owned_env(
        &repo_root,
        &["task", "pause", "1"],
        &[
            ("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new()),
            (
                "XDG_STATE_HOME".to_string(),
                unique_temp_dir("missing-pause-session-state-home")
                    .display()
                    .to_string(),
            ),
        ],
    );
    assert!(output.contains("workspace requires an active task-workspace session credential"));
}

// @verifies WATCH.PAUSE_REJECTS_FOREIGN_SESSION_CREDENTIAL
#[test]
fn task_pause_rejects_a_foreign_session_credential() {
    let repo_root = unique_temp_dir("task-pause-rejects-foreign-credential");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);
    let sibling_start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    let copied_sibling_credential_path = repo_root.join("copied-sibling-pause-credential.json");
    std::fs::copy(
        session_credential_path(&sibling_start_output),
        &copied_sibling_credential_path,
    )
    .expect("failed to copy sibling credential for pause mismatch test");

    let output = run_err_with_owned_env(
        &repo_root,
        &["task", "pause", "1"],
        &[(
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            copied_sibling_credential_path.display().to_string(),
        )],
    );
    assert!(output.contains(
        "task-workspace session credential does not match workspace/task context: task-1"
    ));
}

// @verifies LIFECYCLE.TASK_START.REJECTS_PAUSED_TASKS_WITH_RESUME_GUIDANCE
#[test]
fn task_start_rejects_paused_tasks_with_resume_guidance() {
    let repo_root = unique_temp_dir("task-start-rejects-paused");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["task", "pause", "1"]);

    let output = run_err(&repo_root, &["task", "start", "1"]);
    assert!(output.contains("Task 1 is paused in workspace task-1"));
    assert!(output.contains("kimura task resume 1"));
}

// @verifies LIFECYCLE.TASK_START.ACQUIRES_TASK_WORKSPACE_LEASE
#[test]
fn task_start_records_the_active_task_workspace_lease() {
    let repo_root = unique_temp_dir("task-start-acquires-lease");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    run_ok(&repo_root, &["task", "create", "spec", "task"]);

    let start_output = run_ok(&repo_root, &["task", "start", "1"]);
    let task_home = managed_workspace_path(&repo_root, "1");
    let credential = PathBuf::from(session_credential_path(&start_output));
    assert!(credential.exists());
    assert_eq!(
        credential,
        session_credential_for_workspace(&task_home)
            .expect("expected current session credential for started task workspace")
    );
}

// @verifies LIFECYCLE.TASK_STATUS.STARTED_TASKS_RENDER_ACTIVE
#[test]
fn started_task_status_renders_active_instead_of_planned() {
    let repo_root = unique_temp_dir("started-task-status-active");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    run_ok(&repo_root, &["task", "create", "spec", "task"]);

    let start_output = run_ok(&repo_root, &["task", "start", "1"]);
    let task_home = PathBuf::from(
        start_output
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{start_output}")),
    );

    let status_output = run_ok_in(&task_home, &["task", "status"]);
    assert!(status_output.contains("Status: active"));
    assert_eq!(task_status(&repo_root, "1"), "active");
}

// @verifies LIFECYCLE.TASK_RESUME.REQUIRES_EXPLICIT_RESUME_PATH
#[test]
fn task_resume_is_the_explicit_path_for_paused_tasks() {
    let repo_root = unique_temp_dir("task-resume-explicit-path");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["task", "pause", "1"]);

    let start_output = run_err(&repo_root, &["task", "start", "1"]);
    assert!(start_output.contains("kimura task resume 1"));

    let resume_output = run_ok(&repo_root, &["task", "resume", "1"]);
    assert!(resume_output.contains("Resumed task 1 in workspace task-1"));
}

// @verifies LIFECYCLE.TASK_RESUME.REUSES_EXISTING_TASK_WORKSPACE
#[test]
fn task_resume_reuses_the_existing_task_workspace_home() {
    let repo_root = unique_temp_dir("task-resume-reuses-home");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);
    let start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    let original_workspace_root = PathBuf::from(
        start_output
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{start_output}")),
    );

    run_ok_in(&original_workspace_root, &["task", "pause", "2"]);

    let resume_output = run_ok(&repo_root, &["task", "resume", "2"]);
    assert!(resume_output.contains("Resumed task 2 in workspace task-2"));
    assert!(resume_output.contains(&format!(
        "Workspace root: {}",
        original_workspace_root.display()
    )));
    assert!(original_workspace_root.exists());
}

// @verifies LIFECYCLE.TASK_RESUME.FAILED_SESSION_SETUP_PRESERVES_PAUSED_STATE
#[test]
fn task_resume_failure_before_session_setup_preserves_paused_state() {
    let repo_root = unique_temp_dir("resume-failed-session-setup");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "pause", "1"]);

    let output = run_err_with_owned_env(
        &repo_root,
        &["task", "resume", "1"],
        &blocked_state_home_env(&repo_root, "resume"),
    );
    assert!(
        output.contains("failed"),
        "expected failing resume output, got:\n{output}"
    );

    assert!(workspace_paused(&repo_root, "task-1"));
    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["jj"]["workspace"].as_str().unwrap_or_default(),
        "task-1"
    );
}

// @verifies LIFECYCLE.TASK_RESUME.ACQUIRES_TASK_WORKSPACE_LEASE
#[test]
fn task_resume_records_the_active_task_workspace_lease() {
    let repo_root = unique_temp_dir("task-resume-acquires-lease");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "pause", "1"]);

    let resume_output = run_ok(&repo_root, &["task", "resume", "1"]);
    assert!(resume_output.contains("Resumed task 1 in workspace task-1"));
    let task_home = managed_workspace_path(&repo_root, "1");
    let credential = PathBuf::from(session_credential_path(&resume_output));
    assert!(credential.exists());
    assert_eq!(
        credential,
        session_credential_for_workspace(&task_home)
            .expect("expected current session credential for resumed task workspace")
    );
}

// @verifies LIFECYCLE.TASK_RESUME.MINTS_FRESH_SESSION_CREDENTIAL
#[test]
fn task_resume_mints_a_fresh_session_credential() {
    let repo_root = unique_temp_dir("task-resume-fresh-session-credential");
    init_started_task(&repo_root, "1");

    let original_credential =
        session_credential_for_workspace(&repo_root).expect("expected active session credential");
    run_ok(&repo_root, &["task", "pause", "1"]);

    let resume_output = run_ok(&repo_root, &["task", "resume", "1"]);
    let resumed_credential = PathBuf::from(session_credential_path(&resume_output));
    assert_ne!(resumed_credential, original_credential);
    assert!(resumed_credential.exists());
}

// @verifies LIFECYCLE.TASK_RESUME.EMITS_EXECUTION_BRIEF_WITH_TASK_CONTEXT
#[test]
fn task_resume_emits_execution_brief_with_task_context() {
    let repo_root = unique_temp_dir("task-resume-execution-brief");
    init_started_task(&repo_root, "1");

    let mut task = task_file(&repo_root, "1");
    {
        let root = task
            .as_table_mut()
            .expect("task root should be a TOML table");
        root.insert(
            "description".to_string(),
            Value::String("Resume should replay the full task brief".to_string()),
        );
        root.insert(
            "planned_work".to_string(),
            Value::Array(vec![
                Value::String("re-establish context".to_string()),
                Value::String("continue from paused state".to_string()),
            ]),
        );
    }
    let context = ensure_table(&mut task, "context");
    context.insert(
        "refs".to_string(),
        Value::Array(vec![
            Value::String("specs/bootstrap_and_tasks.rs".to_string()),
            Value::String("src/cli/src/render/task.rs".to_string()),
        ]),
    );
    context.insert(
        "guidance".to_string(),
        Value::Array(vec![
            Value::String("Resumption should be self-explanatory".to_string()),
            Value::String("Do not make the operator re-query the task".to_string()),
        ]),
    );
    {
        let root = task
            .as_table_mut()
            .expect("task root should be a TOML table");
        root.insert(
            "acceptance".to_string(),
            Value::Array(vec![
                Value::Table(Map::from_iter([
                    ("id".to_string(), Value::String("check".to_string())),
                    ("type".to_string(), Value::String("check".to_string())),
                    (
                        "description".to_string(),
                        Value::String("clippy stays green".to_string()),
                    ),
                    (
                        "command".to_string(),
                        Value::String("scripts/verify-rust-clippy.sh".to_string()),
                    ),
                    ("status".to_string(), Value::String("pending".to_string())),
                ])),
                Value::Table(Map::from_iter([
                    ("id".to_string(), Value::String("review".to_string())),
                    ("type".to_string(), Value::String("review".to_string())),
                    (
                        "description".to_string(),
                        Value::String("human review required".to_string()),
                    ),
                    (
                        "reviewer_profile".to_string(),
                        Value::String("maintainer".to_string()),
                    ),
                    ("status".to_string(), Value::String("pending".to_string())),
                ])),
            ]),
        );
    }
    write_task_file(&repo_root, "1", &task);

    run_ok(&repo_root, &["task", "pause", "1"]);
    let output = run_ok(&repo_root, &["task", "resume", "1"]);

    assert!(output.contains("Resumed task 1 in workspace task-1"));
    assert!(output.contains("Execution brief"));
    assert!(output.contains("Task: 1 spec task"));
    assert!(output.contains("Description:"));
    assert!(output.contains("- Resume should replay the full task brief"));
    assert!(output.contains("Planned work:"));
    assert!(output.contains("- re-establish context"));
    assert!(output.contains("- continue from paused state"));
    assert!(output.contains("Context refs:"));
    assert!(output.contains("- specs/bootstrap_and_tasks.rs"));
    assert!(output.contains("- src/cli/src/render/task.rs"));
    assert!(output.contains("Context guidance:"));
    assert!(output.contains("- Resumption should be self-explanatory"));
    assert!(output.contains("- Do not make the operator re-query the task"));
    assert!(output.contains("Acceptance contract:"));
    assert!(output.contains(
        "- [check] check: clippy stays green command=scripts/verify-rust-clippy.sh status=pending"
    ));
    assert!(output
        .contains("- [review] review: human review required reviewer=maintainer status=pending"));
    assert!(output.contains("Workspace: task-1"));
    assert!(output.contains("Change: "));
}

// @verifies TASK_WORKSPACE.CREDENTIALS.PAUSE_OR_RESUME_ROTATES_SESSION_AUTHORITY
#[test]
fn pause_and_resume_rotate_task_workspace_session_authority() {
    let repo_root = unique_temp_dir("pause-resume-rotates-authority");
    init_started_task(&repo_root, "1");
    let task_home = managed_workspace_path(&repo_root, "1");

    let original_credential =
        session_credential_for_workspace(&repo_root).expect("expected active session credential");
    run_ok(&repo_root, &["task", "pause", "1"]);
    assert!(
        !original_credential.exists(),
        "pause should revoke the prior task-workspace credential"
    );

    let resume_output = run_ok(&repo_root, &["task", "resume", "1"]);
    let resumed_credential = PathBuf::from(session_credential_path(&resume_output));
    assert_ne!(resumed_credential, original_credential);
    assert!(resumed_credential.exists());

    let do_output = run_ok_in_with_owned_env(
        &task_home,
        &["do", "post", "resume"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    );
    assert!(do_output.contains("Started active do"));
}

// @verifies WATCH.PAUSED_TASKS_ALLOW_FRESH_RESUME_BY_ANOTHER_AGENT
#[test]
fn paused_tasks_can_be_resumed_from_a_fresh_session_entrypoint() {
    let repo_root = unique_temp_dir("paused-task-resume-from-fresh-session");
    init_started_task(&repo_root, "1");

    let original_credential =
        session_credential_for_workspace(&repo_root).expect("expected active session credential");
    run_ok(&repo_root, &["task", "pause", "1"]);

    let resume_output = run_ok_with_owned_env(
        &repo_root,
        &["task", "resume", "1"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    );
    let output = combined_output(&resume_output);
    assert!(output.contains("Resumed task 1 in workspace task-1"));
    let resumed_credential = PathBuf::from(session_credential_path(&output));
    assert_ne!(resumed_credential, original_credential);
    assert!(resumed_credential.exists());
}

// @verifies LIFECYCLE.TASK_VIEW.PAUSED_TASK_MESSAGE
#[test]
fn task_status_renders_paused_task_when_explicitly_scoped_to_paused_workspace() {
    let repo_root = unique_temp_dir("paused-task-status");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "pause", "1"]);

    let status = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["task", "status"],
        &[(
            String::from("KIMURA_WORKSPACE_NAME"),
            String::from("task-1"),
        )],
    ));
    assert!(status.contains("Workspace: task-1"));
    assert!(status.contains("Paused task: 1"));
    assert!(!status.contains("No active kimura task for workspace: task-1"));
}

// @verifies WATCH.SAME_SESSION_SWITCH_AUTO_PAUSES_PRIOR_LEASE
#[test]
fn same_session_switching_tasks_auto_pauses_the_prior_idle_task_workspace() {
    let repo_root = unique_temp_dir("switch-auto-pauses-prior");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");
    let original_credential =
        session_credential_for_workspace(&task_one_home).expect("expected task 1 session");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);

    let start_output = run_ok_in_with_owned_env(
        &sibling,
        &["task", "start", "2"],
        &[(
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            original_credential.display().to_string(),
        )],
    );
    assert!(start_output.contains("Started task 2 in workspace task-2"));
    assert!(workspace_paused(&repo_root, "task-1"));
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "task-1")),
        "1"
    );

    let paused_status = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["task", "status"],
        &[(
            String::from("KIMURA_WORKSPACE_NAME"),
            String::from("task-1"),
        )],
    ));
    assert!(paused_status.contains("Paused task: 1"));

    let task_two_home = managed_workspace_path(&repo_root, "2");
    let task_two_status = run_ok_in(&task_two_home, &["task", "status"]);
    assert!(task_two_status.contains("Active task: 2"));
}

// @verifies WATCH.MALFORMED_LAUNCHED_SESSION_BINDING_FAILS_CLOSED
#[test]
fn task_start_rejects_malformed_launched_session_binding_env() {
    let repo_root = unique_temp_dir("malformed-launched-session-binding");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);

    let output = run_err_in_with_owned_env(
        &sibling,
        &["task", "start", "2"],
        &[("KIMURA_SESSION_ID".to_string(), "bogus-session".to_string())],
    );
    assert!(output.contains("invalid launched task-workspace session binding"));
    assert!(output.contains("KIMURA_WORKSPACE_NAME"));
}

// @verifies WATCH.MALFORMED_LAUNCHED_SESSION_BINDING_FAILS_CLOSED
#[test]
fn do_rejects_partial_launched_session_binding_env() {
    let repo_root = unique_temp_dir("do-partial-launched-session-binding");
    init_started_task(&repo_root, "1");
    let task_home = active_workspace_root(&repo_root);

    let output = run_err_in_with_owned_env(
        &task_home,
        &["do", "partial", "binding"],
        &[
            ("KIMURA_SESSION_ID".to_string(), String::new()),
            ("KIMURA_WORKSPACE_NAME".to_string(), "task-1".to_string()),
            ("KIMURA_TASK_ID".to_string(), "1".to_string()),
            (
                "KIMURA_REPO_ROOT".to_string(),
                repo_root.display().to_string(),
            ),
            (
                "KIMURA_TASK_WORKSPACE_ROOT".to_string(),
                task_home.display().to_string(),
            ),
        ],
    );
    assert!(output.contains("invalid launched task-workspace session binding"));
    assert!(output.contains("empty KIMURA_SESSION_ID"));
}

// @verifies WATCH.MALFORMED_LAUNCHED_SESSION_BINDING_FAILS_CLOSED
#[test]
fn do_rejects_empty_launched_workspace_name_in_session_binding_env() {
    let repo_root = unique_temp_dir("do-empty-launched-workspace-name");
    init_started_task(&repo_root, "1");
    let task_home = active_workspace_root(&repo_root);

    let output = run_err_in_with_owned_env(
        &task_home,
        &["do", "empty", "workspace", "name"],
        &[
            (
                "KIMURA_SESSION_ID".to_string(),
                "launched-session".to_string(),
            ),
            ("KIMURA_WORKSPACE_NAME".to_string(), String::new()),
            ("KIMURA_TASK_ID".to_string(), "1".to_string()),
            (
                "KIMURA_REPO_ROOT".to_string(),
                repo_root.display().to_string(),
            ),
            (
                "KIMURA_TASK_WORKSPACE_ROOT".to_string(),
                task_home.display().to_string(),
            ),
        ],
    );
    assert!(output.contains("empty KIMURA_WORKSPACE_NAME"));
}

// @verifies WATCH.DIFFERENT_SESSIONS_CAN_HOLD_DIFFERENT_TASK_WORKSPACE_LEASES
#[test]
fn different_sessions_can_hold_different_task_workspace_leases() {
    let repo_root = unique_temp_dir("different-session-leases");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");
    let first_credential =
        session_credential_for_workspace(&task_one_home).expect("expected task 1 session");
    assert!(first_credential.exists());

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
    let second_credential =
        session_credential_for_workspace(&task_two_home).expect("expected task 2 session");

    assert!(first_credential.exists());
    assert!(second_credential.exists());
    assert_ne!(first_credential, second_credential);
    assert!(!workspace_paused(&repo_root, "task-1"));
    assert!(run_ok_in(&task_one_home, &["task", "status"]).contains("Active task: 1"));
    assert!(run_ok_in(&task_two_home, &["task", "status"]).contains("Active task: 2"));
}

// @verifies WATCH.ONE_SESSION_CANNOT_HOLD_MULTIPLE_TASK_LEASES
#[test]
fn starting_a_new_task_revokes_the_prior_task_lease_for_that_session() {
    let repo_root = unique_temp_dir("one-session-cannot-hold-multiple-leases");
    init_started_task(&repo_root, "1");
    let task_one_home = managed_workspace_path(&repo_root, "1");

    let original_credential = session_credential_for_workspace(&task_one_home)
        .expect("expected active session credential");
    assert!(original_credential.exists());

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);
    let task_two_start = run_ok_in_with_owned_env(
        &sibling,
        &["task", "start", "2"],
        &[(
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            original_credential.display().to_string(),
        )],
    );

    assert!(
        !original_credential.exists(),
        "starting task 2 should revoke the prior task 1 session credential"
    );
    assert!(workspace_paused(&repo_root, "task-1"));
    assert!(
        !session_credential_path(&task_two_start).is_empty(),
        "starting task 2 should mint a replacement session credential"
    );
}

// @verifies WATCH.SAME_SESSION_SWITCH_REJECTS_PRIOR_ACTIVE_LOCAL_EXECUTION
#[test]
fn same_session_switching_tasks_rejects_when_the_prior_task_has_active_local_execution() {
    let repo_root = unique_temp_dir("switch-rejects-active-local");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "active", "work"]);
    let task_one_home = managed_workspace_path(&repo_root, "1");
    let original_credential =
        session_credential_for_workspace(&task_one_home).expect("expected task 1 session");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(&sibling, &["task", "create", "workspace", "two", "--root"]);

    let output = run_err_in_with_owned_env(
        &sibling,
        &["task", "start", "2"],
        &[(
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            original_credential.display().to_string(),
        )],
    );
    assert!(output.contains("cannot switch away from task 1 in workspace task-1"));
    assert!(output.contains("close the current do/try first"));
}

#[cfg(unix)]
// @verifies WATCH.UNLEASED_WORKSPACES_DEFAULT_TO_PERMISSION_FRICTION
#[test]
fn pausing_and_resuming_a_managed_workspace_toggles_permission_friction() {
    let repo_root = unique_temp_dir("managed-workspace-permission-friction");
    init_started_task(&repo_root, "1");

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
    assert_ne!(workspace_mode(&task_two_home), 0o000);

    run_ok_in(&task_two_home, &["task", "pause", "2"]);
    assert_eq!(workspace_mode(&task_two_home), 0o000);

    run_ok(&repo_root, &["task", "resume", "2"]);
    assert_ne!(workspace_mode(&task_two_home), 0o000);
}

#[cfg(unix)]
// @verifies WATCH.LEASED_WORKSPACES_PROTECT_REPO_CONTROL_PLANE_FILES
#[test]
fn leased_task_workspaces_apply_repo_control_plane_permission_friction() {
    let repo_root = unique_temp_dir("leased-control-plane-friction");
    init_started_task(&repo_root, "1");

    let task_home = managed_workspace_path(&repo_root, "1");
    let task_path = repo_root.join(".kimura").join("tasks").join("1.toml");
    let workspace_path = workspace_state_path(&repo_root, "task-1");
    let gitignore_path = repo_root.join(".gitignore");

    assert_eq!(file_mode(&task_path), 0o444);
    assert_eq!(file_mode(&workspace_path), 0o444);
    assert_eq!(file_mode(&gitignore_path), 0o444);

    assert!(std::fs::write(&task_path, "tamper\n").is_err());
    assert!(std::fs::write(&workspace_path, "task_id = \"1\"\n").is_err());
    assert!(std::fs::write(&gitignore_path, "tamper\n").is_err());

    run_ok_in(&task_home, &["task", "pause", "1"]);

    assert!(workspace_paused(&repo_root, "task-1"));
    assert_eq!(workspace_mode(&task_home), 0o000);
    assert_ne!(file_mode(&task_path), 0o444);
    assert_ne!(file_mode(&workspace_path), 0o444);
    assert_ne!(file_mode(&gitignore_path), 0o444);
}

#[cfg(unix)]
// @verifies WATCH.LEASED_WORKSPACES_PROTECT_WORKSPACE_LOCAL_CONTROL_SURFACES
#[test]
fn leased_task_workspaces_apply_workspace_local_control_surface_friction() {
    let repo_root = unique_temp_dir("leased-workspace-control-surface-friction");
    init_started_task(&repo_root, "1");

    let task_home = managed_workspace_path(&repo_root, "1");
    let workspace_kimura = task_home.join(".kimura");
    let workspace_jj = task_home.join(".jj");
    let working_copy = workspace_jj.join("working_copy");

    assert_eq!(workspace_mode(&workspace_kimura), 0o555);
    assert_eq!(workspace_mode(&workspace_jj), 0o555);
    assert_eq!(workspace_mode(&working_copy), 0o755);

    assert!(std::fs::write(workspace_kimura.join("tamper"), "tamper\n").is_err());
    assert!(std::fs::write(workspace_jj.join("tamper"), "tamper\n").is_err());
    std::fs::write(working_copy.join("ordinary-write"), "ok\n")
        .expect("expected .jj/working_copy write to stay available");
}

#[cfg(unix)]
// @verifies TASK_WORKSPACE.PATH.PAUSED_PARENT_WORKSPACE_FRICTION_IS_RESTORED_ON_CHILD_HOME_FAILURE
#[test]
fn paused_parent_workspace_relocks_when_child_home_creation_fails() {
    let repo_root = unique_temp_dir("paused-parent-relocks-on-child-home-failure");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["task", "create", "child"]);
    run_ok(&repo_root, &["task", "pause", "1"]);

    let task_one_home = managed_workspace_path(&repo_root, "1");
    assert_eq!(workspace_mode(&task_one_home), 0o000);

    let conflicting_path = managed_workspace_path(&repo_root, "2");
    std::fs::write(&conflicting_path, "conflict\n")
        .expect("failed to create conflicting child workspace path");

    let output = run_err(&repo_root, &["task", "start", "2"]);
    assert!(
        output.contains("failed"),
        "expected child workspace creation to fail, got:\n{output}"
    );
    assert_eq!(workspace_mode(&task_one_home), 0o000);
}

#[test]
fn corrupt_workspace_state_fails_closed_instead_of_defaulting_empty() {
    let repo_root = unique_temp_dir("corrupt-workspace-state");
    init_started_task(&repo_root, "1");

    let state_path = workspace_state_path(&repo_root, "task-1");
    #[cfg(unix)]
    clear_repo_control_plane_permission_friction_for_test(&repo_root);
    std::fs::write(&state_path, "task_id = [not valid toml")
        .expect("failed to corrupt workspace state file");

    let output = run_err_in(&managed_workspace_path(&repo_root, "1"), &["status"]);
    assert!(output.contains("failed to parse TOML file"));
    assert!(output.contains("task-1.toml"));
}

#[cfg(unix)]
// @verifies WATCH.LEASED_WORKSPACES_ALLOW_ORDINARY_READS
#[test]
fn leased_managed_workspaces_keep_ordinary_reads_available() {
    let repo_root = unique_temp_dir("leased-workspace-reads");
    init_started_task(&repo_root, "1");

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
    let readable = task_two_home.join("leased.txt");
    std::fs::write(&readable, "leased workspace\n")
        .unwrap_or_else(|err| panic!("failed to seed readable file {}: {err}", readable.display()));
    establish_jj_baseline_in(&task_two_home, &["leased.txt"]);

    let contents = std::fs::read_to_string(&readable).unwrap_or_else(|err| {
        panic!(
            "failed to read leased workspace file {}: {err}",
            readable.display()
        )
    });
    assert_eq!(contents, "leased workspace\n");
    assert_ne!(workspace_mode(&task_two_home), 0o000);
}
