/**
@module KIMURA.TESTS.ROLLUP
Integration tests that verify rollup planning, lineage rules, provenance, and JJ-backed integration behavior.
*/
// @fileimplements KIMURA.TESTS.ROLLUP
mod common;

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use common::*;
use toml::Value;

fn run_git_in(cwd: &std::path::Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("failed to run git {:?} in {}: {err}", args, cwd.display()));
    if !output.status.success() {
        panic!(
            "command failed: git {:?} in {}\n{}",
            args,
            cwd.display(),
            combined_output(&output)
        );
    }
    combined_output(&output)
}

fn configure_git_identity(repo_root: &std::path::Path) {
    run_git_in(repo_root, &["config", "user.name", "Kimura Tests"]);
    run_git_in(
        repo_root,
        &["config", "user.email", "kimura-tests@example.com"],
    );
}

fn run_jj_in_with_home(cwd: &std::path::Path, args: &[&str], home: &std::path::Path) -> String {
    let output = Command::new("jj")
        .current_dir(cwd)
        .args(args)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .output()
        .unwrap_or_else(|err| panic!("failed to run jj {:?} in {}: {err}", args, cwd.display()));
    if !output.status.success() {
        panic!(
            "command failed: jj {:?} in {}\n{}",
            args,
            cwd.display(),
            combined_output(&output)
        );
    }
    combined_output(&output)
}

fn run_kimura_in_with_home(
    cwd: &std::path::Path,
    repo_root: &std::path::Path,
    args: &[&str],
    home: &std::path::Path,
) -> String {
    let output = Command::new(binary_path())
        .current_dir(cwd)
        .args(args)
        .env("XDG_STATE_HOME", signoff_state_home(repo_root))
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .output()
        .unwrap_or_else(|err| {
            panic!(
                "failed to run kimura {:?} in {}: {err}",
                args,
                cwd.display()
            )
        });
    if !output.status.success() {
        panic!(
            "command failed: kimura {:?} in {}\n{}",
            args,
            cwd.display(),
            combined_output(&output)
        );
    }
    combined_output(&output)
}

// @verifies LIFECYCLE.ROLLUP.REJECTS_OPEN_TASKS
#[test]
fn rollup_rejects_open_tasks() {
    let repo_root = unique_temp_dir("rollup-open-task");
    init_started_task(&repo_root, "1");

    let output = run_err(&repo_root, &["rollup", "1"]);
    assert!(output.contains("task 1 is not accepted and cannot be rolled up"));
}

// @verifies LIFECYCLE.ROLLUP.REJECTS_ACCEPTED_PARENT_WITH_UNROLLED_DESCENDANTS
#[test]
fn rollup_rejects_accepted_parent_with_unrolled_descendants() {
    let repo_root = unique_temp_dir("rollup-unrolled-descendants");
    init_started_task(&repo_root, "1");
    let parent_home = managed_workspace_path(&repo_root, "1");
    write_file(&parent_home, "child.txt", "base\n");
    establish_jj_baseline_in(&parent_home, &["child.txt"]);
    run_ok(&repo_root, &["task", "pause", "1"]);
    run_ok(&repo_root, &["task", "resume", "1"]);

    run_ok(&repo_root, &["task", "create", "--parent", "1", "child"]);
    let (child_home, child_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&child_home, &["do", "child", "work"], &child_env);
    fs::write(child_home.join("child.txt"), "child rolled content\n")
        .expect("failed to write child task content");
    run_jj_ok_in(&child_home, &["describe", "-m", "child work"]);
    run_ok_in_with_owned_env(&child_home, &["done"], &child_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    let mut parent = task_file(&repo_root, "1");
    let root = parent
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert("status".to_string(), Value::String("accepted".to_string()));
    let closeout = ensure_table(&mut parent, "closeout");
    closeout.insert(
        "accepted_at".to_string(),
        Value::String("2026-04-11T00:00:00Z".to_string()),
    );
    write_task_file(&repo_root, "1", &parent);

    let output = run_err(&repo_root, &["rollup", "1"]);
    assert!(
        output.contains("task 1 still has live descendant tasks that must be rolled up first: 2")
    );
}

// @verifies LIFECYCLE.ROLLUP.FOLDS_ACCEPTED_SIBLINGS_INTO_PARENT
#[test]
fn rollup_folds_accepted_siblings_into_open_parent_and_archives_sources() {
    let repo_root = unique_temp_dir("rollup-into-parent");
    init_started_task(&repo_root, "1");
    let parent_home = managed_workspace_path(&repo_root, "1");
    write_file(&parent_home, "child2.txt", "base child2\n");
    write_file(&parent_home, "child3.txt", "base child3\n");
    establish_jj_baseline_in(&parent_home, &["child2.txt", "child3.txt"]);
    run_ok(&repo_root, &["task", "pause", "1"]);
    run_ok(&repo_root, &["task", "resume", "1"]);

    run_ok(
        &repo_root,
        &["task", "create", "--parent", "1", "child", "two"],
    );
    let (child_two_home, child_two_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&child_two_home, &["do", "child", "two"], &child_two_env);
    fs::write(child_two_home.join("child2.txt"), "rolled child 2\n")
        .expect("failed to write child two content");
    run_jj_ok_in(&child_two_home, &["describe", "-m", "child two"]);
    run_ok_in_with_owned_env(&child_two_home, &["done"], &child_two_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    run_ok(
        &repo_root,
        &["task", "create", "--parent", "1", "child", "three"],
    );
    let (child_three_home, child_three_env) = bind_task_to_managed_home(&repo_root, "3");
    run_ok_in_with_owned_env(
        &child_three_home,
        &["do", "child", "three"],
        &child_three_env,
    );
    fs::write(child_three_home.join("child3.txt"), "rolled child 3\n")
        .expect("failed to write child three content");
    run_jj_ok_in(&child_three_home, &["describe", "-m", "child three"]);
    run_ok_in_with_owned_env(&child_three_home, &["done"], &child_three_env);
    run_ok(&repo_root, &["task", "accept", "3"]);

    let output = run_ok(&repo_root, &["rollup", "2", "3"]);
    assert!(output.contains("Included tasks: 2, 3"));
    assert!(output.contains("Target task: 1"));
    assert!(output.contains("Archived tasks:"));
    assert!(output.contains("- 2"));
    assert!(output.contains("- 3"));

    assert_eq!(
        fs::read_to_string(parent_home.join("child2.txt")).expect("failed to read child2.txt"),
        "rolled child 2\n"
    );
    assert_eq!(
        fs::read_to_string(parent_home.join("child3.txt")).expect("failed to read child3.txt"),
        "rolled child 3\n"
    );

    let archived_two = archived_task_file(&repo_root, "2");
    let archived_three = archived_task_file(&repo_root, "3");
    let rollup_id = archived_two["closeout"]["rollup_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert_eq!(
        archived_two["status"].as_str().unwrap_or_default(),
        "rolled_up"
    );
    assert_eq!(
        archived_three["status"].as_str().unwrap_or_default(),
        "rolled_up"
    );
    assert!(!rollup_id.is_empty());
    assert_eq!(
        archived_three["closeout"]["rollup_id"]
            .as_str()
            .unwrap_or_default(),
        rollup_id
    );

    let record = rollup_record(&repo_root);
    assert_eq!(record["target_task_id"].as_str().unwrap_or_default(), "1");
    assert_eq!(
        record["task_ids"]
            .as_array()
            .expect("task_ids should be an array")
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>(),
        vec!["2", "3"]
    );
}

// @verifies LIFECYCLE.ROLLUP.FOLDS_COMPLETED_CHILD_WORK_INTO_PARENT
#[test]
fn rollup_uses_latest_completed_do_checkpoint_content_not_successor_baseline() {
    let repo_root = unique_temp_dir("rollup-uses-do-checkpoint-content");
    init_started_task(&repo_root, "1");
    let parent_home = managed_workspace_path(&repo_root, "1");
    write_file(&parent_home, "child2.txt", "base child2\n");
    establish_jj_baseline_in(&parent_home, &["child2.txt"]);
    run_ok(&repo_root, &["task", "pause", "1"]);
    run_ok(&repo_root, &["task", "resume", "1"]);

    run_ok(
        &repo_root,
        &["task", "create", "--parent", "1", "child", "two"],
    );
    let (child_two_home, child_two_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&child_two_home, &["do", "child", "two"], &child_two_env);
    fs::write(child_two_home.join("child2.txt"), "rolled child 2\n")
        .expect("failed to write child two content");
    run_jj_ok_in(&child_two_home, &["describe", "-m", "child two"]);
    run_ok_in_with_owned_env(&child_two_home, &["done"], &child_two_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    let output = run_ok(&repo_root, &["rollup", "2"]);
    assert!(output.contains("Included tasks: 2"));
    assert!(output.contains("Target task: 1"));
    assert_eq!(
        fs::read_to_string(parent_home.join("child2.txt")).expect("failed to read child2.txt"),
        "rolled child 2\n"
    );
}

// @verifies LIFECYCLE.ROLLUP.LEAVES_PARENT_WORKSPACE_AT_THE_MERGED_RESULT
#[test]
fn rollup_keeps_parent_workspace_merged_with_repo_watcher_running() {
    struct RepoWatchStartGuard<'a> {
        repo_root: &'a std::path::Path,
    }

    impl Drop for RepoWatchStartGuard<'_> {
        fn drop(&mut self) {
            let _ = run_cli(self.repo_root, &["watch", "stop"]);
        }
    }

    let repo_root = unique_temp_dir("rollup-parent-merged-with-watcher");
    init_started_task(&repo_root, "1");
    let parent_home = managed_workspace_path(&repo_root, "1");
    write_file(&parent_home, "child2.txt", "base child2\n");
    write_file(&parent_home, "child3.txt", "base child3\n");
    establish_jj_baseline_in(&parent_home, &["child2.txt", "child3.txt"]);
    run_ok(&repo_root, &["task", "pause", "1"]);
    run_ok(&repo_root, &["task", "resume", "1"]);

    run_ok(
        &repo_root,
        &["task", "create", "--parent", "1", "child", "two"],
    );
    let (child_two_home, child_two_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&child_two_home, &["do", "child", "two"], &child_two_env);
    fs::write(child_two_home.join("child2.txt"), "rolled child 2\n")
        .expect("failed to write child two content");
    run_jj_ok_in(&child_two_home, &["describe", "-m", "child two"]);
    run_ok_in_with_owned_env(&child_two_home, &["done"], &child_two_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    run_ok(
        &repo_root,
        &["task", "create", "--parent", "1", "child", "three"],
    );
    let (child_three_home, child_three_env) = bind_task_to_managed_home(&repo_root, "3");
    run_ok_in_with_owned_env(
        &child_three_home,
        &["do", "child", "three"],
        &child_three_env,
    );
    fs::write(child_three_home.join("child3.txt"), "rolled child 3\n")
        .expect("failed to write child three content");
    run_jj_ok_in(&child_three_home, &["describe", "-m", "child three"]);
    run_ok_in_with_owned_env(&child_three_home, &["done"], &child_three_env);
    run_ok(&repo_root, &["task", "accept", "3"]);

    let _ = run_cli(&repo_root, &["watch", "start", "--poll-ms", "50"]);
    let _watch = RepoWatchStartGuard {
        repo_root: &repo_root,
    };
    let heartbeat_before = watch_runtime_state(&repo_root, "repo")["heartbeat_at"]
        .as_str()
        .unwrap_or_default()
        .to_string();

    let output = run_ok(&repo_root, &["rollup", "2", "3"]);
    assert!(output.contains("Included tasks: 2, 3"));

    wait_until(
        "repo watcher heartbeat after rollup",
        std::time::Duration::from_secs(5),
        || {
            watch_runtime_state(&repo_root, "repo")["heartbeat_at"]
                .as_str()
                .unwrap_or_default()
                != heartbeat_before
        },
    );

    assert_eq!(
        fs::read_to_string(parent_home.join("child2.txt")).expect("failed to read child2.txt"),
        "rolled child 2\n"
    );
    assert_eq!(
        fs::read_to_string(parent_home.join("child3.txt")).expect("failed to read child3.txt"),
        "rolled child 3\n"
    );

    let status = run_ok(&repo_root, &["watch", "status"]);
    assert!(
        !status.contains("Last restore workspace: task-1"),
        "repo watcher should not restore the parent workspace after rollup:\n{status}"
    );
}

// @verifies LIFECYCLE.TASK_STATUS.DESCENDANT_PROGRESS_PROMOTES_THE_PARENT
#[test]
fn parent_task_with_descendant_progress_renders_active() {
    let repo_root = unique_temp_dir("parent-status-active-from-descendants");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    run_ok(&repo_root, &["task", "create", "--root", "parent"]);
    assert_eq!(task_status(&repo_root, "1"), "planned");

    run_ok(&repo_root, &["task", "create", "--parent", "1", "child"]);
    assert_eq!(task_status(&repo_root, "1"), "active");

    run_ok(&repo_root, &["task", "start", "2"]);
    let child_home = managed_workspace_path(&repo_root, "2");
    run_ok_in(&child_home, &["do", "child", "work"]);
    write_file(&child_home, "child.txt", "rolled child\n");
    run_ok_in(&child_home, &["done"]);
    run_ok(&repo_root, &["task", "accept", "2"]);
    run_ok(&repo_root, &["rollup", "2"]);

    assert_eq!(task_status(&repo_root, "1"), "active");
    let parent_show = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(parent_show.contains("Status: active"));
}

// @verifies LIFECYCLE.ROLLUP.ARCHIVES_ACCEPTED_CHILDREN_WHILE_PARENT_REMAINS_ACTIVE
#[cfg(unix)]
#[test]
fn rollup_archives_sources_under_active_parent_task_contract_friction() {
    let repo_root = unique_temp_dir("rollup-parent-task-friction");
    init_started_task(&repo_root, "1");
    let parent_home = managed_workspace_path(&repo_root, "1");
    write_file(&parent_home, "child2.txt", "base child2\n");
    write_file(&parent_home, "child3.txt", "base child3\n");
    establish_jj_baseline_in(&parent_home, &["child2.txt", "child3.txt"]);
    run_ok(&repo_root, &["task", "pause", "1"]);
    run_ok(&repo_root, &["task", "resume", "1"]);

    run_ok(
        &repo_root,
        &["task", "create", "--parent", "1", "child", "two"],
    );
    let (child_two_home, child_two_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&child_two_home, &["do", "child", "two"], &child_two_env);
    fs::write(child_two_home.join("child2.txt"), "rolled child 2\n")
        .expect("failed to write child two content");
    run_jj_ok_in(&child_two_home, &["describe", "-m", "child two"]);
    run_ok_in_with_owned_env(&child_two_home, &["done"], &child_two_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    run_ok(
        &repo_root,
        &["task", "create", "--parent", "1", "child", "three"],
    );
    let (child_three_home, child_three_env) = bind_task_to_managed_home(&repo_root, "3");
    run_ok_in_with_owned_env(
        &child_three_home,
        &["do", "child", "three"],
        &child_three_env,
    );
    fs::write(child_three_home.join("child3.txt"), "rolled child 3\n")
        .expect("failed to write child three content");
    run_jj_ok_in(&child_three_home, &["describe", "-m", "child three"]);
    run_ok_in_with_owned_env(&child_three_home, &["done"], &child_three_env);
    run_ok(&repo_root, &["task", "accept", "3"]);

    let tasks_dir = repo_root.join(".kimura").join("tasks");
    fs::set_permissions(&tasks_dir, fs::Permissions::from_mode(0o555))
        .expect("lock task contract dir");

    let output = run_ok(&repo_root, &["rollup", "2", "3"]);
    assert!(output.contains("Included tasks: 2, 3"));

    let archive_dir = tasks_dir.join("archive");
    assert!(archive_dir.is_dir(), "archive dir should be created");
    assert!(
        archive_dir.join("2.toml").is_file(),
        "task 2 should be archived"
    );
    assert!(
        archive_dir.join("3.toml").is_file(),
        "task 3 should be archived"
    );
}

// @verifies LIFECYCLE.ROLLUP.ARCHIVES_TOP_LEVEL_TASKS_ONTO_CONFIGURED_BASE
#[test]
fn rollup_archives_accepted_top_level_tasks_onto_configured_base() {
    let repo_root = unique_temp_dir("rollup-onto-base");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    write_file(&repo_root, "task1.txt", "base one\n");
    write_file(&repo_root, "task2.txt", "base two\n");
    establish_jj_baseline(&repo_root, &["task1.txt", "task2.txt"]);
    let rollup_base = revision_change_id(&repo_root, "@-");
    set_rollup_base(&repo_root, &rollup_base);

    run_ok(&repo_root, &["task", "create", "--root", "task", "one"]);
    let (task_one_home, task_one_env) = bind_task_to_managed_home(&repo_root, "1");
    run_ok_in_with_owned_env(&task_one_home, &["do", "task", "one"], &task_one_env);
    fs::write(task_one_home.join("task1.txt"), "rolled top task one\n")
        .expect("failed to write task one content");
    run_jj_ok_in(&task_one_home, &["describe", "-m", "task one"]);
    run_ok_in_with_owned_env(&task_one_home, &["done"], &task_one_env);
    run_ok(&repo_root, &["task", "accept", "1"]);

    run_ok(&repo_root, &["task", "create", "--root", "task", "two"]);
    let (task_two_home, task_two_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&task_two_home, &["do", "task", "two"], &task_two_env);
    fs::write(task_two_home.join("task2.txt"), "rolled top task two\n")
        .expect("failed to write task two content");
    run_jj_ok_in(&task_two_home, &["describe", "-m", "task two"]);
    run_ok_in_with_owned_env(&task_two_home, &["done"], &task_two_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    let output = run_ok(&repo_root, &["rollup", "1", "2"]);
    assert!(output.contains(&format!("Base: {rollup_base}")));

    let record = rollup_record(&repo_root);
    assert_eq!(
        record["base_revision"].as_str().unwrap_or_default(),
        rollup_base
    );
    let result_change_id = record["result_change_id"]
        .as_str()
        .expect("result_change_id should be recorded")
        .to_string();
    assert_eq!(
        record
            .get("target_task_id")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        ""
    );
    let task_one_output = run_jj(
        &repo_root,
        &["file", "show", "-r", &result_change_id, "task1.txt"],
    );
    assert!(
        task_one_output.status.success(),
        "jj file show failed: {}",
        combined_output(&task_one_output)
    );
    assert_eq!(
        String::from_utf8_lossy(&task_one_output.stdout),
        "rolled top task one\n"
    );
    let task_two_output = run_jj(
        &repo_root,
        &["file", "show", "-r", &result_change_id, "task2.txt"],
    );
    assert!(
        task_two_output.status.success(),
        "jj file show failed: {}",
        combined_output(&task_two_output)
    );
    assert_eq!(
        String::from_utf8_lossy(&task_two_output.stdout),
        "rolled top task two\n"
    );

    assert_eq!(
        archived_task_file(&repo_root, "1")["status"]
            .as_str()
            .unwrap_or_default(),
        "rolled_up"
    );
    assert_eq!(
        archived_task_file(&repo_root, "2")["status"]
            .as_str()
            .unwrap_or_default(),
        "rolled_up"
    );
}

// @verifies LIFECYCLE.ROLLUP.CLEANS_UP_EPHEMERAL_BASE_WORKSPACE
#[test]
fn rollup_onto_base_forgets_and_removes_the_temporary_rollup_workspace() {
    let repo_root = unique_temp_dir("rollup-base-workspace-cleanup");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    write_file(&repo_root, "task1.txt", "base one\n");
    write_file(&repo_root, "task2.txt", "base two\n");
    establish_jj_baseline(&repo_root, &["task1.txt", "task2.txt"]);
    let rollup_base = revision_change_id(&repo_root, "@-");
    set_rollup_base(&repo_root, &rollup_base);

    run_ok(&repo_root, &["task", "create", "--root", "task", "one"]);
    let (task_one_home, task_one_env) = bind_task_to_managed_home(&repo_root, "1");
    run_ok_in_with_owned_env(&task_one_home, &["do", "task", "one"], &task_one_env);
    fs::write(task_one_home.join("task1.txt"), "rolled top task one\n")
        .expect("failed to write task one content");
    run_jj_ok_in(&task_one_home, &["describe", "-m", "task one"]);
    run_ok_in_with_owned_env(&task_one_home, &["done"], &task_one_env);
    run_ok(&repo_root, &["task", "accept", "1"]);

    run_ok(&repo_root, &["task", "create", "--root", "task", "two"]);
    let (task_two_home, task_two_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&task_two_home, &["do", "task", "two"], &task_two_env);
    fs::write(task_two_home.join("task2.txt"), "rolled top task two\n")
        .expect("failed to write task two content");
    run_jj_ok_in(&task_two_home, &["describe", "-m", "task two"]);
    run_ok_in_with_owned_env(&task_two_home, &["done"], &task_two_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    run_ok(&repo_root, &["rollup", "1", "2"]);

    let record = rollup_record(&repo_root);
    let workspace = record["workspace"]
        .as_str()
        .expect("workspace should be recorded")
        .to_string();
    let workspace_root = PathBuf::from(
        record["workspace_root"]
            .as_str()
            .expect("workspace_root should be recorded"),
    );

    assert!(!workspace_root.exists());
    assert!(!jj_workspace_names(&repo_root)
        .iter()
        .any(|name| name == &workspace));
}

#[test]
fn rollup_onto_base_cleans_up_temporary_workspace_after_failure() {
    let repo_root = unique_temp_dir("rollup-base-workspace-cleanup-failure");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    write_file(&repo_root, "task1.txt", "base one\n");
    establish_jj_baseline(&repo_root, &["task1.txt"]);
    set_rollup_base(&repo_root, "this-revision-does-not-exist");

    run_ok(&repo_root, &["task", "create", "--root", "task", "one"]);
    let (task_one_home, task_one_env) = bind_task_to_managed_home(&repo_root, "1");
    run_ok_in_with_owned_env(&task_one_home, &["do", "task", "one"], &task_one_env);
    fs::write(task_one_home.join("task1.txt"), "rolled top task one\n")
        .expect("failed to write task one content");
    run_jj_ok_in(&task_one_home, &["describe", "-m", "task one"]);
    run_ok_in_with_owned_env(&task_one_home, &["done"], &task_one_env);
    run_ok(&repo_root, &["task", "accept", "1"]);

    let output = run_err(&repo_root, &["rollup", "1"]);
    assert!(output.contains("this-revision-does-not-exist"));
    assert!(!jj_workspace_names(&repo_root)
        .iter()
        .any(|name| name.starts_with("rollup-")));
    let managed_root = repo_root.join(".kimura-workspaces");
    let lingering = fs::read_dir(&managed_root)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().to_string())
                .filter(|name| name.starts_with("rollup-"))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert!(
        lingering.is_empty(),
        "expected no lingering rollup workspaces, found: {lingering:?}"
    );
}

#[cfg(unix)]
#[test]
fn rollup_into_parent_relocks_a_paused_parent_when_rollup_fails() {
    let repo_root = unique_temp_dir("rollup-parent-relocks-on-failure");
    init_started_task(&repo_root, "1");
    let parent_home = managed_workspace_path(&repo_root, "1");
    write_file(&parent_home, "child2.txt", "base child2\n");
    establish_jj_baseline_in(&parent_home, &["child2.txt"]);
    run_ok(&repo_root, &["task", "pause", "1"]);

    run_ok(
        &repo_root,
        &["task", "create", "--parent", "1", "child", "two"],
    );
    let (child_two_home, child_two_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&child_two_home, &["do", "child", "two"], &child_two_env);
    fs::write(child_two_home.join("child2.txt"), "rolled child 2\n")
        .expect("failed to write child two content");
    run_jj_ok_in(&child_two_home, &["describe", "-m", "child two"]);
    run_ok_in_with_owned_env(&child_two_home, &["done"], &child_two_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    let mut child = task_file(&repo_root, "2");
    child["do_history"][0]["change_id"] = Value::String("this-change-does-not-exist".to_string());
    write_task_file(&repo_root, "2", &child);

    let output = run_err(&repo_root, &["rollup", "2"]);
    assert!(output.contains("this-change-does-not-exist"));
    assert_eq!(workspace_mode(&parent_home), 0o000);
}

// @verifies LIFECYCLE.ROLLUP.REMOVES_ARCHIVED_SOURCE_TASK_WORKSPACES
#[test]
fn rollup_removes_archived_source_task_workspaces() {
    let repo_root = unique_temp_dir("rollup-removes-source-workspaces");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "task1.txt", "base one\n");
    write_file(&repo_root, "task2.txt", "base two\n");
    establish_jj_baseline(&repo_root, &["task1.txt", "task2.txt"]);
    let rollup_base = revision_change_id(&repo_root, "@-");
    set_rollup_base(&repo_root, &rollup_base);
    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );

    run_ok(&repo_root, &["task", "create", "--root", "task", "one"]);
    let task_one_start = run_ok_in(&sibling, &["task", "start", "2"]);
    let task_one_home = PathBuf::from(
        task_one_start
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{task_one_start}")),
    );
    let mut task_two = task_file(&repo_root, "2");
    let root = task_two
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert("status".to_string(), Value::String("accepted".to_string()));
    let closeout = ensure_table(&mut task_two, "closeout");
    closeout.insert(
        "accepted_at".to_string(),
        Value::String("2026-04-13T00:00:00Z".to_string()),
    );
    write_task_file(&repo_root, "2", &task_two);

    run_ok(&repo_root, &["task", "create", "--root", "task", "two"]);
    let task_two_start = run_ok_in(&sibling, &["task", "start", "3"]);
    let task_two_home = PathBuf::from(
        task_two_start
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{task_two_start}")),
    );
    let mut task_three = task_file(&repo_root, "3");
    let root = task_three
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert("status".to_string(), Value::String("accepted".to_string()));
    let closeout = ensure_table(&mut task_three, "closeout");
    closeout.insert(
        "accepted_at".to_string(),
        Value::String("2026-04-13T00:00:01Z".to_string()),
    );
    write_task_file(&repo_root, "3", &task_three);

    run_ok(&repo_root, &["rollup", "2", "3"]);

    assert!(!task_one_home.exists());
    assert!(!task_two_home.exists());
    let workspace_names = jj_workspace_names(&repo_root);
    assert!(!workspace_names.iter().any(|name| name == "task-2"));
    assert!(!workspace_names.iter().any(|name| name == "task-3"));
}

// @verifies LIFECYCLE.ROLLUP.PRESERVES_SOURCE_TASK_IDENTITY
#[test]
fn rollup_preserves_contributing_source_task_identities() {
    let repo_root = unique_temp_dir("rollup-preserves-source-task-identity");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    write_file(&repo_root, "task1.txt", "base one\n");
    write_file(&repo_root, "task2.txt", "base two\n");
    establish_jj_baseline(&repo_root, &["task1.txt", "task2.txt"]);
    let rollup_base = revision_change_id(&repo_root, "@-");
    set_rollup_base(&repo_root, &rollup_base);

    run_ok(&repo_root, &["task", "create", "--root", "task", "one"]);
    let (task_one_home, task_one_env) = bind_task_to_managed_home(&repo_root, "1");
    run_ok_in_with_owned_env(&task_one_home, &["do", "task", "one"], &task_one_env);
    fs::write(task_one_home.join("task1.txt"), "rolled top task one\n")
        .expect("failed to write task one content");
    run_jj_ok_in(&task_one_home, &["describe", "-m", "task one"]);
    run_ok_in_with_owned_env(&task_one_home, &["done"], &task_one_env);
    run_ok(&repo_root, &["task", "accept", "1"]);

    run_ok(&repo_root, &["task", "create", "--root", "task", "two"]);
    let (task_two_home, task_two_env) = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in_with_owned_env(&task_two_home, &["do", "task", "two"], &task_two_env);
    fs::write(task_two_home.join("task2.txt"), "rolled top task two\n")
        .expect("failed to write task two content");
    run_jj_ok_in(&task_two_home, &["describe", "-m", "task two"]);
    run_ok_in_with_owned_env(&task_two_home, &["done"], &task_two_env);
    run_ok(&repo_root, &["task", "accept", "2"]);

    run_ok(&repo_root, &["rollup", "1", "2"]);

    let record = rollup_record(&repo_root);
    let rollup_id = record["id"].as_str().unwrap_or_default().to_string();
    assert_eq!(
        record["task_ids"]
            .as_array()
            .expect("task_ids should be an array")
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>(),
        vec!["1", "2"]
    );
    assert!(!repo_root
        .join(".kimura")
        .join("tasks")
        .join("1.toml")
        .exists());
    assert!(!repo_root
        .join(".kimura")
        .join("tasks")
        .join("2.toml")
        .exists());
    assert_eq!(
        archived_task_file(&repo_root, "1")["closeout"]["rollup_id"]
            .as_str()
            .unwrap_or_default(),
        rollup_id
    );
    assert_eq!(
        archived_task_file(&repo_root, "2")["closeout"]["rollup_id"]
            .as_str()
            .unwrap_or_default(),
        rollup_id
    );
}

// @verifies LIFECYCLE.ROLLUP.HAS_NO_VCS_REMOTE_SIDE_EFFECTS
#[test]
fn rollup_has_no_git_remote_side_effects() {
    let remote_root = unique_temp_dir("rollup-remote-side-effects-remote");
    run_git_in(&remote_root, &["init", "--bare", "--initial-branch=main"]);

    let seed_root = unique_temp_dir("rollup-remote-side-effects-seed");
    run_git_in(&seed_root, &["init", "--initial-branch=main"]);
    configure_git_identity(&seed_root);
    write_file(&seed_root, "README.md", "seed\n");
    run_git_in(&seed_root, &["add", "README.md"]);
    run_git_in(&seed_root, &["commit", "-m", "seed"]);
    run_git_in(
        &seed_root,
        &[
            "remote",
            "add",
            "origin",
            remote_root.to_str().expect("utf-8 path"),
        ],
    );
    run_git_in(&seed_root, &["push", "-u", "origin", "main"]);

    let repo_root = unique_temp_dir("rollup-remote-side-effects-repo");
    run_git_in(
        &std::env::temp_dir(),
        &[
            "clone",
            remote_root.to_str().expect("utf-8 path"),
            repo_root.to_str().expect("utf-8 path"),
        ],
    );
    configure_git_identity(&repo_root);
    let test_home = repo_root.join(".tmp-home");
    fs::create_dir_all(&test_home).expect("failed to create temporary test home");
    run_kimura_in_with_home(&repo_root, &repo_root, &["init"], &test_home);

    let other_root = unique_temp_dir("rollup-remote-side-effects-other");
    run_git_in(
        &std::env::temp_dir(),
        &[
            "clone",
            remote_root.to_str().expect("utf-8 path"),
            other_root.to_str().expect("utf-8 path"),
        ],
    );
    configure_git_identity(&other_root);
    write_file(&other_root, "remote.txt", "advanced remote\n");
    run_git_in(&other_root, &["add", "remote.txt"]);
    run_git_in(&other_root, &["commit", "-m", "advance remote"]);
    run_git_in(&other_root, &["push", "origin", "main"]);

    let remote_head_before = run_git_in(&remote_root, &["rev-parse", "refs/heads/main"])
        .trim()
        .to_string();
    let local_origin_before = run_git_in(&repo_root, &["rev-parse", "refs/remotes/origin/main"])
        .trim()
        .to_string();
    assert_ne!(local_origin_before, remote_head_before);

    write_file(&repo_root, "task1.txt", "base one\n");
    write_file(&repo_root, "task2.txt", "base two\n");
    run_jj_in_with_home(
        &repo_root,
        &["file", "track", "task1.txt", "task2.txt"],
        &test_home,
    );
    run_jj_in_with_home(&repo_root, &["commit", "-m", "baseline"], &test_home);
    let rollup_base = run_jj_in_with_home(
        &repo_root,
        &["log", "-r", "@-", "--no-graph", "-T", "change_id"],
        &test_home,
    )
    .trim()
    .to_string();
    set_rollup_base(&repo_root, &rollup_base);

    run_kimura_in_with_home(
        &repo_root,
        &repo_root,
        &["task", "create", "--root", "task", "one"],
        &test_home,
    );
    let task_one_start =
        run_kimura_in_with_home(&repo_root, &repo_root, &["task", "start", "1"], &test_home);
    let task_one_home = PathBuf::from(
        task_one_start
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{task_one_start}")),
    );
    let task_one_env = vec![
        (
            "XDG_STATE_HOME".to_string(),
            signoff_state_home(&repo_root).display().to_string(),
        ),
        ("HOME".to_string(), test_home.display().to_string()),
        (
            "XDG_CONFIG_HOME".to_string(),
            test_home.join(".config").display().to_string(),
        ),
        (
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            task_one_start
                .lines()
                .find_map(|line| line.strip_prefix("Session credential path: "))
                .unwrap_or_else(|| {
                    panic!("missing session credential path in output:\n{task_one_start}")
                })
                .to_string(),
        ),
    ];
    run_ok_in_with_owned_env(&task_one_home, &["do", "task", "one"], &task_one_env);
    fs::write(task_one_home.join("task1.txt"), "rolled top task one\n")
        .expect("failed to write task one content");
    run_jj_in_with_home(&task_one_home, &["describe", "-m", "task one"], &test_home);
    run_ok_in_with_owned_env(&task_one_home, &["done"], &task_one_env);
    run_kimura_in_with_home(&repo_root, &repo_root, &["task", "accept", "1"], &test_home);

    run_kimura_in_with_home(
        &repo_root,
        &repo_root,
        &["task", "create", "--root", "task", "two"],
        &test_home,
    );
    let task_two_start =
        run_kimura_in_with_home(&repo_root, &repo_root, &["task", "start", "2"], &test_home);
    let task_two_home = PathBuf::from(
        task_two_start
            .lines()
            .find_map(|line| line.strip_prefix("Workspace root: "))
            .unwrap_or_else(|| panic!("missing workspace root in output:\n{task_two_start}")),
    );
    let task_two_env = vec![
        (
            "XDG_STATE_HOME".to_string(),
            signoff_state_home(&repo_root).display().to_string(),
        ),
        ("HOME".to_string(), test_home.display().to_string()),
        (
            "XDG_CONFIG_HOME".to_string(),
            test_home.join(".config").display().to_string(),
        ),
        (
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            task_two_start
                .lines()
                .find_map(|line| line.strip_prefix("Session credential path: "))
                .unwrap_or_else(|| {
                    panic!("missing session credential path in output:\n{task_two_start}")
                })
                .to_string(),
        ),
    ];
    run_ok_in_with_owned_env(&task_two_home, &["do", "task", "two"], &task_two_env);
    fs::write(task_two_home.join("task2.txt"), "rolled top task two\n")
        .expect("failed to write task two content");
    run_jj_in_with_home(&task_two_home, &["describe", "-m", "task two"], &test_home);
    run_ok_in_with_owned_env(&task_two_home, &["done"], &task_two_env);
    run_kimura_in_with_home(&repo_root, &repo_root, &["task", "accept", "2"], &test_home);

    run_kimura_in_with_home(&repo_root, &repo_root, &["rollup", "1", "2"], &test_home);

    let remote_head_after = run_git_in(&remote_root, &["rev-parse", "refs/heads/main"])
        .trim()
        .to_string();
    let local_origin_after = run_git_in(&repo_root, &["rev-parse", "refs/remotes/origin/main"])
        .trim()
        .to_string();

    assert_eq!(remote_head_after, remote_head_before);
    assert_eq!(local_origin_after, local_origin_before);
}
