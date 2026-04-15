/**
@module KIMURA.TESTS.TASK_LIFECYCLE
Integration tests that verify task cancel behavior, archival rules, and lifecycle edge conditions.
*/
// @fileimplements KIMURA.TESTS.TASK_LIFECYCLE
mod common;

use std::fs;

use common::*;

// @verifies LIFECYCLE.TASK_CANCEL.DELETES_DRAFT_TASKS
#[test]
fn task_cancel_deletes_draft_tasks_without_history() {
    let repo_root = unique_temp_dir("cancel-draft-delete");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    run_ok(&repo_root, &["task", "create", "draft", "task"]);

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Task cancel result: 1"));
    assert!(output.contains("Deleted: yes"));
    assert!(output.contains("Archived: no"));

    assert!(!repo_root
        .join(".kimura")
        .join("tasks")
        .join("1.toml")
        .exists());
    assert!(!repo_root
        .join(".kimura")
        .join("tasks")
        .join("archive")
        .join("1.toml")
        .exists());
}

// @verifies LIFECYCLE.TASK_CANCEL.ARCHIVES_HISTORY_BEARING_TASKS_AND_CLEARS_RUNTIME
#[test]
fn task_cancel_archives_history_bearing_tasks_and_clears_runtime_bindings() {
    let repo_root = unique_temp_dir("cancel-archive-history");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "cancelable", "work"]);

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(output.contains("Cleared workspaces: task-1"));

    let archived_path = repo_root
        .join(".kimura")
        .join("tasks")
        .join("archive")
        .join("1.toml");
    assert!(!repo_root
        .join(".kimura")
        .join("tasks")
        .join("1.toml")
        .exists());
    assert!(archived_path.exists());

    let archived = {
        let raw = fs::read_to_string(&archived_path).unwrap_or_else(|err| {
            panic!(
                "failed to read archived task {}: {err}",
                archived_path.display()
            )
        });
        raw.parse::<Value>().unwrap_or_else(|err| {
            panic!(
                "failed to parse archived task {}: {err}",
                archived_path.display()
            )
        })
    };
    assert_eq!(archived["status"].as_str().unwrap_or_default(), "canceled");
    assert!(!archived["closeout"]["canceled_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(!archived["closeout"]["archived_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());

    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "task-1")),
        ""
    );
    assert!(!local_state_path(&repo_root, "task-1").exists());
    assert!(!execution_authorization_path(&repo_root, "task-1").exists());
}

// @verifies LIFECYCLE.TASK_CANCEL.ARCHIVES_FORK_SOURCE_TASKS
#[test]
fn task_cancel_archives_fork_source_tasks_even_without_local_execution_history() {
    let repo_root = unique_temp_dir("cancel-archives-fork-source");
    init_started_task(&repo_root, "1");
    let forked_id = run_ok(&repo_root, &["task", "fork", "1"]);
    assert!(forked_id.contains("Forked task 1 into task 2"));

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));

    assert!(!repo_root
        .join(".kimura")
        .join("tasks")
        .join("1.toml")
        .exists());
    assert!(repo_root
        .join(".kimura")
        .join("tasks")
        .join("archive")
        .join("1.toml")
        .exists());
}

// @verifies LIFECYCLE.TASK_CANCEL.REMOVES_MANAGED_TASK_WORKSPACE_HOME
#[test]
fn task_cancel_forgets_and_removes_managed_task_workspaces() {
    let repo_root = unique_temp_dir("cancel-removes-managed-workspace");
    init_started_task(&repo_root, "1");

    run_ok(
        &repo_root,
        &["task", "create", "--root", "managed", "workspace"],
    );
    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    let start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    let task_home = managed_workspace_path(&repo_root, "2");
    let credential_path = start_output
        .lines()
        .find_map(|line| line.strip_prefix("Session credential path: "))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| panic!("missing session credential path in output:\n{start_output}"));
    let task_env = vec![
        (
            "XDG_STATE_HOME".to_string(),
            signoff_state_home(&repo_root).display().to_string(),
        ),
        (
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            credential_path,
        ),
    ];
    run_ok_in_with_owned_env(&task_home, &["do", "managed", "work"], &task_env);
    fs::write(task_home.join("managed.txt"), "managed\n")
        .expect("failed to write managed task content");
    run_jj_ok_in(&task_home, &["describe", "-m", "managed task"]);
    run_ok_in_with_owned_env(&task_home, &["done"], &task_env);

    assert!(task_home.exists());
    assert!(jj_workspace_names(&repo_root)
        .iter()
        .any(|name| name == "task-2"));

    let output = run_ok_in(&task_home, &["task", "cancel", "2"]);
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(!task_home.exists());
    assert!(!jj_workspace_names(&repo_root)
        .iter()
        .any(|name| name == "task-2"));
}

// @verifies LIFECYCLE.TASK_CANCEL.NO_ARCHIVE_FORCES_DELETE
#[test]
fn task_cancel_no_archive_forces_delete_even_with_history() {
    let repo_root = unique_temp_dir("cancel-no-archive");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "force", "delete"]);

    let output = run_ok(&repo_root, &["task", "cancel", "1", "--no-archive"]);
    assert!(output.contains("Deleted: yes"));
    assert!(output.contains("Archived: no"));

    assert!(!repo_root
        .join(".kimura")
        .join("tasks")
        .join("1.toml")
        .exists());
    assert!(!repo_root
        .join(".kimura")
        .join("tasks")
        .join("archive")
        .join("1.toml")
        .exists());
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "default")),
        ""
    );
}

// @verifies LIFECYCLE.TASK_CANCEL.NO_ARCHIVE_REQUIRES_FORCE_TO_BREAK_FORK_PROVENANCE
#[test]
fn task_cancel_no_archive_requires_force_for_fork_sources() {
    let repo_root = unique_temp_dir("cancel-no-archive-fork-source");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "fork", "1"]);

    let output = run_err(&repo_root, &["task", "cancel", "1", "--no-archive"]);
    assert!(
        output.contains("task 1 is a fork source; deleting it with --no-archive requires --force")
    );

    let forced = run_ok(
        &repo_root,
        &["task", "cancel", "1", "--no-archive", "--force"],
    );
    assert!(forced.contains("Deleted: yes"));
    assert!(forced.contains("Archived: no"));
}

// @verifies LIFECYCLE.TASK_CANCEL.CASCADES_TO_DESCENDANTS
#[test]
fn task_cancel_cascades_regular_behavior_through_descendants() {
    let repo_root = unique_temp_dir("cancel-cascade");
    init_started_task(&repo_root, "1");
    run_ok_in_active_workspace(&repo_root, &["do", "parent", "history"]);
    write_file(&repo_root, "parent.txt", "parent\n");
    run_ok_in_active_workspace(&repo_root, &["done"]);

    run_ok_in_active_workspace(&repo_root, &["task", "create", "child"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok_in_active_workspace(&repo_root, &["do", "child", "history"]);
    write_file(&repo_root, "child.txt", "child\n");
    run_ok_in_active_workspace(&repo_root, &["done"]);

    let grandchild_output =
        run_ok_in_active_workspace(&repo_root, &["task", "create", "grandchild"]);
    assert!(grandchild_output.contains("Created task 3: grandchild"));

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Task cancel result: 1"));
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(output.contains("Cascaded tasks: 3, 2"));

    assert!(repo_root
        .join(".kimura")
        .join("tasks")
        .join("archive")
        .join("1.toml")
        .exists());
    assert!(repo_root
        .join(".kimura")
        .join("tasks")
        .join("archive")
        .join("2.toml")
        .exists());
    assert!(
        !repo_root
            .join(".kimura")
            .join("tasks")
            .join("3.toml")
            .exists(),
        "draft descendant should be deleted by regular cancel behavior"
    );
}

// @verifies LIFECYCLE.TASK_CANCEL.ARCHIVES_PARENT_WHEN_DESCENDANT_HAS_HISTORY
#[test]
fn task_cancel_archives_parent_when_descendant_has_history() {
    let repo_root = unique_temp_dir("cancel-parent-archives-on-descendant-history");
    init_started_task(&repo_root, "1");

    let child_output = run_ok_in_active_workspace(&repo_root, &["task", "create", "child"]);
    assert!(child_output.contains("Created task 2: child"));
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok_in_active_workspace(&repo_root, &["do", "child", "history"]);
    write_file(&repo_root, "child.txt", "child\n");
    run_ok_in_active_workspace(&repo_root, &["done"]);

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Task cancel result: 1"));
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(output.contains("Cascaded tasks: 2"));

    let parent_archived = archived_task_file(&repo_root, "1");
    let child_archived = archived_task_file(&repo_root, "2");
    assert_eq!(
        parent_archived["status"].as_str().unwrap_or_default(),
        "canceled"
    );
    assert_eq!(
        child_archived["status"].as_str().unwrap_or_default(),
        "canceled"
    );
    assert!(!parent_archived["closeout"]["archived_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(!child_archived["closeout"]["archived_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
}
