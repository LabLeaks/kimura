mod common;

use std::fs;
use std::path::PathBuf;

use common::*;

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
    write_file(&repo_root, "child.txt", "base\n");
    establish_jj_baseline(&repo_root, &["child.txt"]);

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
    write_file(&repo_root, "child2.txt", "base child2\n");
    write_file(&repo_root, "child3.txt", "base child3\n");
    establish_jj_baseline(&repo_root, &["child2.txt", "child3.txt"]);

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
        fs::read_to_string(repo_root.join("child2.txt")).expect("failed to read child2.txt"),
        "rolled child 2\n"
    );
    assert_eq!(
        fs::read_to_string(repo_root.join("child3.txt")).expect("failed to read child3.txt"),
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

    run_ok(
        &repo_root,
        &["task", "create", "--no-parent", "task", "one"],
    );
    let (task_one_home, task_one_env) = bind_task_to_managed_home(&repo_root, "1");
    run_ok_in_with_owned_env(&task_one_home, &["do", "task", "one"], &task_one_env);
    fs::write(task_one_home.join("task1.txt"), "rolled top task one\n")
        .expect("failed to write task one content");
    run_jj_ok_in(&task_one_home, &["describe", "-m", "task one"]);
    run_ok_in_with_owned_env(&task_one_home, &["done"], &task_one_env);
    run_ok(&repo_root, &["task", "accept", "1"]);

    run_ok(
        &repo_root,
        &["task", "create", "--no-parent", "task", "two"],
    );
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
    assert_eq!(
        record
            .get("target_task_id")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        ""
    );
    let workspace_root = PathBuf::from(
        record["workspace_root"]
            .as_str()
            .expect("workspace_root should be recorded"),
    );
    assert_eq!(
        fs::read_to_string(workspace_root.join("task1.txt")).expect("failed to read rolled task1"),
        "rolled top task one\n"
    );
    assert_eq!(
        fs::read_to_string(workspace_root.join("task2.txt")).expect("failed to read rolled task2"),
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
