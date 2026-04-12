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
    run_ok(&repo_root, &["do", "cancelable", "work"]);

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(output.contains("Cleared workspaces: default"));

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
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "default")),
        ""
    );
    assert!(!local_state_path(&repo_root, "default").exists());
    assert!(!lease_state_path(&repo_root, "default").exists());
}

// @verifies LIFECYCLE.TASK_CANCEL.ARCHIVES_CLONE_SOURCE_TASKS
#[test]
fn task_cancel_archives_clone_source_tasks_even_without_local_execution_history() {
    let repo_root = unique_temp_dir("cancel-archives-clone-source");
    init_started_task(&repo_root, "1");
    let cloned_id = run_ok(&repo_root, &["task", "clone", "1"]);
    assert!(cloned_id.contains("Cloned task 1 into task 2"));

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

// @verifies LIFECYCLE.TASK_CANCEL.NO_ARCHIVE_FORCES_DELETE
#[test]
fn task_cancel_no_archive_forces_delete_even_with_history() {
    let repo_root = unique_temp_dir("cancel-no-archive");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "force", "delete"]);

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

// @verifies LIFECYCLE.TASK_CANCEL.NO_ARCHIVE_REQUIRES_FORCE_TO_BREAK_CLONE_PROVENANCE
#[test]
fn task_cancel_no_archive_requires_force_for_clone_sources() {
    let repo_root = unique_temp_dir("cancel-no-archive-clone-source");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "clone", "1"]);

    let output = run_err(&repo_root, &["task", "cancel", "1", "--no-archive"]);
    assert!(
        output.contains("task 1 is a clone source; deleting it with --no-archive requires --force")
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
    run_ok(&repo_root, &["do", "parent", "history"]);
    write_file(&repo_root, "parent.txt", "parent\n");
    run_ok(&repo_root, &["done"]);

    run_ok(&repo_root, &["task", "create", "child"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["do", "child", "history"]);
    write_file(&repo_root, "child.txt", "child\n");
    run_ok(&repo_root, &["done"]);

    let grandchild_output = run_ok(&repo_root, &["task", "create", "grandchild"]);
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

    let child_output = run_ok(&repo_root, &["task", "create", "child"]);
    assert!(child_output.contains("Created task 2: child"));
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["do", "child", "history"]);
    write_file(&repo_root, "child.txt", "child\n");
    run_ok(&repo_root, &["done"]);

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
