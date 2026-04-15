// @fileimplements KIMURA.TESTS.TASK_LIFECYCLE
mod common;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use common::*;
use toml::Value;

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

fn forked_task_id(output: &str) -> String {
    output
        .lines()
        .find_map(|line| line.strip_prefix("Forked task "))
        .and_then(|line| line.split(" into task ").nth(1))
        .map(str::trim)
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| panic!("missing forked task id in output:\n{output}"))
}

fn output_workspace_root(output: &str) -> PathBuf {
    output
        .lines()
        .find_map(|line| line.strip_prefix("Workspace root: "))
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("missing workspace root in output:\n{output}"))
}

fn reenter_task_workspace(repo_root: &std::path::Path, task_id: &str) -> PathBuf {
    let resume_output = Command::new(binary_path())
        .current_dir(repo_root)
        .args(["task", "resume", task_id])
        .env("XDG_STATE_HOME", signoff_state_home(repo_root))
        .output()
        .unwrap_or_else(|err| panic!("failed to run kimura task resume {task_id}: {err}"));
    if resume_output.status.success() {
        return output_workspace_root(&combined_output(&resume_output));
    }
    let resume_rendered = combined_output(&resume_output);
    if resume_rendered.contains(&format!("task is not paused: {task_id}")) {
        let start_output = Command::new(binary_path())
            .current_dir(repo_root)
            .args(["task", "start", task_id])
            .env("XDG_STATE_HOME", signoff_state_home(repo_root))
            .output()
            .unwrap_or_else(|err| panic!("failed to run kimura task start {task_id}: {err}"));
        if !start_output.status.success() {
            panic!(
                "failed to re-enter task {task_id} via start:\n{}",
                combined_output(&start_output)
            );
        }
        return output_workspace_root(&combined_output(&start_output));
    }
    panic!("failed to re-enter task {task_id} via resume:\n{resume_rendered}");
}

// @verifies LIFECYCLE.TASK_FORK.CREATES_DISTINCT_TASK_IDENTITY
#[test]
fn task_fork_creates_a_distinct_task_id() {
    let repo_root = unique_temp_dir("task-fork-distinct-task");
    init_started_task(&repo_root, "1");
    let output = run_ok(&repo_root, &["task", "fork", "1"]);
    let forked_id = forked_task_id(&output);

    assert_ne!(forked_id, "1");
}

// @verifies TASK_WORKSPACE.RECOVERY.TASK_FORK_PRESERVES_IMMUTABLE_CONTRACT
#[test]
fn task_fork_preserves_the_immutable_task_contract() {
    let repo_root = unique_temp_dir("task-fork-contract-copy");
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
    run_ok_in_active_workspace(&repo_root, &["do", "source", "history"]);
    run_ok_in_active_workspace(&repo_root, &["done"]);

    let source = task_file(&repo_root, "1");
    let forked_id = forked_task_id(&run_ok(&repo_root, &["task", "fork", "1"]));
    let forked = task_file(&repo_root, &forked_id);

    assert_eq!(forked["title"], source["title"]);
    assert_eq!(
        forked
            .get("parent_task")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        source
            .get("parent_task")
            .and_then(Value::as_str)
            .unwrap_or_default()
    );
    assert_eq!(
        forked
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
        forked
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        source
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or_default()
    );
    assert_eq!(
        forked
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
        forked
            .get("context")
            .cloned()
            .unwrap_or(Value::Table(Default::default())),
        source
            .get("context")
            .cloned()
            .unwrap_or(Value::Table(Default::default()))
    );
    assert_eq!(
        acceptance_contract_items(&forked),
        acceptance_contract_items(&source)
    );
    assert_eq!(forked["forked_from_task"].as_str().unwrap_or_default(), "1");
    assert_eq!(
        forked
            .get("do_history")
            .and_then(Value::as_array)
            .map_or(0, Vec::len),
        0
    );
    assert_eq!(
        forked
            .get("archived_tries")
            .and_then(Value::as_array)
            .map_or(0, Vec::len),
        0
    );
    assert_eq!(forked["status"].as_str().unwrap_or_default(), "planned");
}

// @verifies TASK_WORKSPACE.RECOVERY.TASK_FORK_IS_NOT_FOR_METADATA_EDITS
#[test]
fn task_fork_is_not_the_path_for_metadata_edits() {
    let repo_root = unique_temp_dir("task-fork-not-for-metadata-edits");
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
        vec![Value::Table(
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
        )],
    );

    let source = task_file(&repo_root, "1");
    let forked_id = forked_task_id(&run_ok(&repo_root, &["task", "fork", "1"]));
    let forked = task_file(&repo_root, &forked_id);

    assert_eq!(
        forked
            .get("description")
            .cloned()
            .unwrap_or(Value::String(String::new())),
        source
            .get("description")
            .cloned()
            .unwrap_or(Value::String(String::new()))
    );
    assert_eq!(
        forked
            .get("planned_work")
            .cloned()
            .unwrap_or(Value::Array(Vec::new())),
        source
            .get("planned_work")
            .cloned()
            .unwrap_or(Value::Array(Vec::new()))
    );
    assert_eq!(
        forked
            .get("context")
            .cloned()
            .unwrap_or(Value::Table(Default::default())),
        source
            .get("context")
            .cloned()
            .unwrap_or(Value::Table(Default::default()))
    );
    assert_eq!(
        acceptance_contract_items(&forked),
        acceptance_contract_items(&source)
    );
}

// @verifies LIFECYCLE.TASK_FORK.CREATES_FRESH_TASK_WORKSPACE_FROM_CURRENT_SOURCE_STATE
#[test]
fn task_fork_creates_a_fresh_workspace_seeded_from_the_current_source_state() {
    let repo_root = unique_temp_dir("task-fork-workspace-copy");
    init_started_task(&repo_root, "1");
    let source_home = managed_workspace_path(&repo_root, "1");
    write_file(&source_home, "keep.txt", "baseline\n");
    write_file(&source_home, "remove.txt", "remove me\n");
    establish_jj_baseline_in(&source_home, &["keep.txt", "remove.txt"]);
    write_file(&source_home, "keep.txt", "dirty keep\n");
    fs::remove_file(source_home.join("remove.txt")).expect("failed to remove tracked file");
    write_file(&source_home, "new.txt", "new dirty file\n");

    let fork_output = run_ok_in(&source_home, &["task", "fork", "1"]);
    let forked_id = forked_task_id(&fork_output);
    let source = task_file(&repo_root, "1");

    let start_output = run_ok(&repo_root, &["task", "start", &forked_id]);
    let forked_workspace_root = output_workspace_root(&start_output);
    let forked = task_file(&repo_root, &forked_id);

    assert_ne!(forked_workspace_root, repo_root);
    assert_ne!(
        forked["jj"]["workspace"].as_str().unwrap_or_default(),
        source["jj"]["workspace"].as_str().unwrap_or_default()
    );
    assert_ne!(
        forked["jj"]["change_id"].as_str().unwrap_or_default(),
        source["jj"]["change_id"].as_str().unwrap_or_default()
    );
    assert_eq!(
        fs::read_to_string(forked_workspace_root.join("keep.txt"))
            .expect("failed to read dirty kept file"),
        "dirty keep\n"
    );
    assert!(
        !forked_workspace_root.join("remove.txt").exists(),
        "fork should preserve tracked deletions from the source workspace"
    );
    assert_eq!(
        fs::read_to_string(forked_workspace_root.join("new.txt"))
            .expect("failed to read new dirty file"),
        "new dirty file\n"
    );
}

// @verifies LIFECYCLE.TASK_FORK.RECORDS_DISTRIBUTED_PROVENANCE_ON_TASKS
#[test]
fn task_fork_records_distributed_provenance_on_source_and_fork() {
    let repo_root = unique_temp_dir("task-fork-distributed-provenance");
    init_started_task(&repo_root, "1");

    let fork_two = forked_task_id(&run_ok(&repo_root, &["task", "fork", "1"]));
    let fork_three = forked_task_id(&run_ok(&repo_root, &["task", "fork", &fork_two]));
    let source = task_file(&repo_root, "1");
    let second = task_file(&repo_root, &fork_two);
    let third = task_file(&repo_root, &fork_three);

    assert!(source["has_forks"].as_bool().unwrap_or(false));
    assert_eq!(second["forked_from_task"].as_str().unwrap_or_default(), "1");
    assert_eq!(third["forked_from_task"].as_str().unwrap_or_default(), "2");
    assert_eq!(fork_two, "2");
    assert_eq!(fork_three, "3");
}

// @verifies TASK_WORKSPACE.RECOVERY.FORK_PROVENANCE_LIVES_ON_TASKS
#[test]
fn fork_provenance_can_be_reconstructed_from_live_and_archived_tasks() {
    let repo_root = unique_temp_dir("task-fork-provenance-reconstruction");
    init_started_task(&repo_root, "1");

    let fork_two = forked_task_id(&run_ok(&repo_root, &["task", "fork", "1"]));
    let fork_three = forked_task_id(&run_ok(&repo_root, &["task", "fork", &fork_two]));
    run_ok(&repo_root, &["task", "cancel", "1"]);

    let archived_source = archived_task_file(&repo_root, "1");
    let second = task_file(&repo_root, &fork_two);
    let third = task_file(&repo_root, &fork_three);

    assert!(archived_source["has_forks"].as_bool().unwrap_or(false));
    assert_eq!(second["forked_from_task"].as_str().unwrap_or_default(), "1");
    assert_eq!(third["forked_from_task"].as_str().unwrap_or_default(), "2");
}

// @verifies TASK_WORKSPACE.RECOVERY.TASK_FORK_SUPPORTS_CONTINUATION_WHEN_AUTHORITY_IS_LOST
#[test]
fn task_fork_supports_continuation_when_authority_is_lost() {
    let repo_root = unique_temp_dir("task-fork-stranded-continuation");
    init_started_task(&repo_root, "1");
    let source_home = managed_workspace_path(&repo_root, "1");
    write_file(&source_home, "stranded.txt", "dirty stranded progress\n");
    strand_active_task(&repo_root);

    let output = run_ok_in(&source_home, &["task", "fork", "1"]);
    let forked_id = forked_task_id(&output);
    let start_output = run_ok(&repo_root, &["task", "start", &forked_id]);
    let forked_workspace_root = output_workspace_root(&start_output);

    assert_eq!(
        fs::read_to_string(forked_workspace_root.join("stranded.txt"))
            .expect("failed to read stranded progress"),
        "dirty stranded progress\n"
    );
}

// @verifies TASK_WORKSPACE.RECOVERY.TASK_FORK_SUPPORTS_PARALLEL_SOLUTIONING
#[test]
fn task_fork_supports_parallel_isolated_solution_paths() {
    let repo_root = unique_temp_dir("task-fork-parallel-solutioning");
    init_started_task(&repo_root, "1");
    let source_home = managed_workspace_path(&repo_root, "1");
    write_file(&source_home, "solution.txt", "baseline\n");
    establish_jj_baseline_in(&source_home, &["solution.txt"]);

    let fork_two = forked_task_id(&run_ok_in(&source_home, &["task", "fork", "1"]));
    let fork_three = forked_task_id(&run_ok_in(&source_home, &["task", "fork", "1"]));

    let fork_two_home = reenter_task_workspace(&repo_root, &fork_two);
    write_file(&fork_two_home, "solution.txt", "solution A\n");
    run_ok(&repo_root, &["task", "pause", &fork_two]);

    let fork_three_home = reenter_task_workspace(&repo_root, &fork_three);
    assert_eq!(
        fs::read_to_string(fork_three_home.join("solution.txt"))
            .expect("failed to read second fork solution"),
        "baseline\n"
    );
    write_file(&fork_three_home, "solution.txt", "solution B\n");

    let fork_two_home = reenter_task_workspace(&repo_root, &fork_two);
    assert_eq!(
        fs::read_to_string(fork_two_home.join("solution.txt"))
            .expect("failed to read first fork solution"),
        "solution A\n"
    );
    let fork_three_home = reenter_task_workspace(&repo_root, &fork_three);
    assert_eq!(
        fs::read_to_string(fork_three_home.join("solution.txt"))
            .expect("failed to read second fork solution"),
        "solution B\n"
    );
}

// @verifies LIFECYCLE.ROLLUP.REJECTS_MULTIPLE_TASKS_FROM_THE_SAME_FORK_LINEAGE
#[test]
fn rollup_rejects_multiple_tasks_from_the_same_fork_lineage() {
    let repo_root = unique_temp_dir("rollup-fork-lineage-conflict");
    init_started_task(&repo_root, "1");

    let fork_two = forked_task_id(&run_ok(&repo_root, &["task", "fork", "1"]));
    let fork_three = forked_task_id(&run_ok(&repo_root, &["task", "fork", "1"]));
    run_ok(&repo_root, &["task", "accept", &fork_two]);
    run_ok(&repo_root, &["task", "accept", &fork_three]);

    let output = run_err(&repo_root, &["rollup", &fork_two, &fork_three]);
    assert!(
        output.contains("rollup selection cannot include multiple tasks from fork lineage 1: 2, 3")
    );
}
