mod common;

use std::fs;
use std::path::PathBuf;

use common::*;
use toml::Value;

fn cloned_task_id(output: &str) -> String {
    output
        .lines()
        .find_map(|line| line.strip_prefix("Cloned task "))
        .and_then(|line| line.split(" into task ").nth(1))
        .map(str::trim)
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| panic!("missing cloned task id in output:\n{output}"))
}

fn output_workspace_root(output: &str) -> PathBuf {
    output
        .lines()
        .find_map(|line| line.strip_prefix("Workspace root: "))
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("missing workspace root in output:\n{output}"))
}

// @verifies LIFECYCLE.TASK_CLONE.CREATES_DISTINCT_TASK_WITH_EXACT_CONTRACT_COPY
#[test]
fn task_clone_creates_a_distinct_task_id() {
    let repo_root = unique_temp_dir("task-clone-distinct-task");
    init_started_task(&repo_root, "1");
    let output = run_ok(&repo_root, &["task", "clone", "1"]);
    let cloned_id = cloned_task_id(&output);

    assert_ne!(cloned_id, "1");
}

// @verifies TASK_WORKSPACE.RECOVERY.COPY_LINEAGE_PRESERVES_IMMUTABLE_CONTRACT
#[test]
fn task_clone_preserves_the_immutable_task_contract() {
    let repo_root = unique_temp_dir("task-clone-contract-copy");
    init_started_task(&repo_root, "1");
    set_task_context_refs(&repo_root, "1", vec!["src/lib.rs", "specs/watch.rs"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["keep the contract narrow"],
        vec!["add command surface", "prove it honestly"],
    );
    set_task_acceptance(
        &repo_root,
        "1",
        vec![
            Value::Table(
                [
                    ("id".to_string(), Value::String("check.clippy".to_string())),
                    ("type".to_string(), Value::String("check".to_string())),
                    (
                        "description".to_string(),
                        Value::String("Clippy stays green".to_string()),
                    ),
                    (
                        "command".to_string(),
                        Value::String("scripts/verify-rust-clippy.sh".to_string()),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
            Value::Table(
                [
                    ("id".to_string(), Value::String("review.design".to_string())),
                    ("type".to_string(), Value::String("review".to_string())),
                    (
                        "description".to_string(),
                        Value::String("Design review".to_string()),
                    ),
                    (
                        "reviewer_profile".to_string(),
                        Value::String("arch".to_string()),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
        ],
    );
    run_ok(&repo_root, &["do", "source", "history"]);
    run_ok(&repo_root, &["done"]);

    let source = task_file(&repo_root, "1");
    let cloned_id = cloned_task_id(&run_ok(&repo_root, &["task", "clone", "1"]));
    let cloned = task_file(&repo_root, &cloned_id);

    assert_eq!(cloned["title"], source["title"]);
    assert_eq!(
        cloned
            .get("parent_task")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        source
            .get("parent_task")
            .and_then(Value::as_str)
            .unwrap_or_default()
    );
    assert_eq!(
        cloned
            .get("depends_on")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        source
            .get("depends_on")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    );
    assert_eq!(
        cloned
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        source
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or_default()
    );
    assert_eq!(
        cloned
            .get("planned_work")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        source
            .get("planned_work")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    );
    assert_eq!(
        cloned
            .get("context")
            .cloned()
            .unwrap_or(Value::Table(Default::default())),
        source
            .get("context")
            .cloned()
            .unwrap_or(Value::Table(Default::default()))
    );
    assert_eq!(
        acceptance_contract_items(&cloned),
        acceptance_contract_items(&source)
    );
    assert_eq!(cloned["cloned_from_task"].as_str().unwrap_or_default(), "1");
    assert_eq!(
        cloned
            .get("do_history")
            .and_then(Value::as_array)
            .map_or(0, Vec::len),
        0
    );
    assert_eq!(
        cloned
            .get("archived_tries")
            .and_then(Value::as_array)
            .map_or(0, Vec::len),
        0
    );
    assert_eq!(cloned["status"].as_str().unwrap_or_default(), "planned");
}

// @verifies LIFECYCLE.TASK_CLONE.CREATES_FRESH_TASK_WORKSPACE_FROM_SOURCE_CHANGE
#[test]
fn task_clone_creates_a_fresh_workspace_seeded_from_the_source_change() {
    let repo_root = unique_temp_dir("task-clone-workspace-copy");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "clone.txt", "cloned workspace content\n");
    run_jj_ok(&repo_root, &["file", "track", "clone.txt"]);

    let clone_output = run_ok(&repo_root, &["task", "clone", "1"]);
    let cloned_id = cloned_task_id(&clone_output);
    let source = task_file(&repo_root, "1");

    let start_output = run_ok(&repo_root, &["task", "start", &cloned_id]);
    let cloned_workspace_root = output_workspace_root(&start_output);
    let cloned = task_file(&repo_root, &cloned_id);

    assert_ne!(cloned_workspace_root, repo_root);
    assert_ne!(
        cloned["jj"]["workspace"].as_str().unwrap_or_default(),
        source["jj"]["workspace"].as_str().unwrap_or_default()
    );
    assert_ne!(
        cloned["jj"]["change_id"].as_str().unwrap_or_default(),
        source["jj"]["change_id"].as_str().unwrap_or_default()
    );
    assert_eq!(
        fs::read_to_string(cloned_workspace_root.join("clone.txt"))
            .expect("failed to read cloned workspace file"),
        "cloned workspace content\n"
    );
}

// @verifies LIFECYCLE.TASK_CLONE.RECORDS_DISTRIBUTED_PROVENANCE_ON_TASKS
#[test]
fn task_clone_records_distributed_provenance_on_source_and_clone() {
    let repo_root = unique_temp_dir("task-clone-distributed-provenance");
    init_started_task(&repo_root, "1");

    let clone_two = cloned_task_id(&run_ok(&repo_root, &["task", "clone", "1"]));
    let clone_three = cloned_task_id(&run_ok(&repo_root, &["task", "clone", &clone_two]));
    let source = task_file(&repo_root, "1");
    let second = task_file(&repo_root, &clone_two);
    let third = task_file(&repo_root, &clone_three);

    assert!(source["has_clones"].as_bool().unwrap_or(false));
    assert_eq!(second["cloned_from_task"].as_str().unwrap_or_default(), "1");
    assert_eq!(third["cloned_from_task"].as_str().unwrap_or_default(), "2");
    assert_eq!(clone_two, "2");
    assert_eq!(clone_three, "3");
}

// @verifies TASK_WORKSPACE.RECOVERY.CLONE_PROVENANCE_LIVES_ON_TASKS
#[test]
fn clone_provenance_can_be_reconstructed_from_live_and_archived_tasks() {
    let repo_root = unique_temp_dir("task-clone-provenance-reconstruction");
    init_started_task(&repo_root, "1");

    let clone_two = cloned_task_id(&run_ok(&repo_root, &["task", "clone", "1"]));
    let clone_three = cloned_task_id(&run_ok(&repo_root, &["task", "clone", &clone_two]));
    run_ok(&repo_root, &["task", "cancel", "1"]);

    let archived_source = archived_task_file(&repo_root, "1");
    let second = task_file(&repo_root, &clone_two);
    let third = task_file(&repo_root, &clone_three);

    assert!(archived_source["has_clones"].as_bool().unwrap_or(false));
    assert_eq!(second["cloned_from_task"].as_str().unwrap_or_default(), "1");
    assert_eq!(third["cloned_from_task"].as_str().unwrap_or_default(), "2");
}

// @verifies LIFECYCLE.ROLLUP.REQUIRES_CANONICAL_SELECTION_ACROSS_TASK_COPIES
#[test]
fn rollup_rejects_multiple_tasks_from_the_same_clone_lineage() {
    let repo_root = unique_temp_dir("rollup-clone-lineage-conflict");
    init_started_task(&repo_root, "1");

    let clone_two = cloned_task_id(&run_ok(&repo_root, &["task", "clone", "1"]));
    let clone_three = cloned_task_id(&run_ok(&repo_root, &["task", "clone", "1"]));
    run_ok(&repo_root, &["task", "accept", &clone_two]);
    run_ok(&repo_root, &["task", "accept", &clone_three]);

    let output = run_err(&repo_root, &["rollup", &clone_two, &clone_three]);
    assert!(output
        .contains("rollup selection cannot include multiple tasks from clone lineage 1: 2, 3"));
}
