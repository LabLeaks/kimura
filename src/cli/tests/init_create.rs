/**
@module KIMURA.TESTS.INIT
Integration tests that verify repository initialization together with the first task-creation, inheritance, and child workspace-seeding flows layered on top of that bootstrap.
*/
// @fileimplements KIMURA.TESTS.INIT
mod common;

use std::fs;
use std::process::Command;
use std::sync::{Arc, Barrier};
use std::thread;

use common::*;

// @verifies LIFECYCLE.INIT.EMPTY_REPO_REQUIRES_EXPLICIT_VCS
#[test]
fn init_requires_explicit_vcs_in_empty_directory() {
    let repo_root = unique_temp_dir("init-empty-needs-vcs");
    let output = run_err(&repo_root, &["init"]);
    assert!(output.contains("could not detect an existing jj or git repo"));
    assert!(output.contains("kimura init --vcs=jj"));
}

// @verifies LIFECYCLE.INIT.BOOTSTRAPS_NEW_JJ_REPO
#[test]
fn init_bootstraps_new_jj_repo_when_requested() {
    let repo_root = unique_temp_dir("init-new-jj");
    let output = run_ok(&repo_root, &["init", "--vcs", "jj"]);
    assert!(output.contains("Initialized kimura repo:"));
    assert!(output.contains("VCS: created new colocated jj repo"));
    assert!(repo_root.join("kimura.toml").exists());
    assert!(repo_root.join(".kimura").join("tasks").exists());
    assert_eq!(
        run_jj_ok(&repo_root, &["root"]).trim(),
        normalized_path_string(&repo_root),
        "jj root should equal the initialized repo root after init"
    );
}

// @verifies LIFECYCLE.REPO_CONFIG.CANONICAL_PATH_IS_KIMURA_TOML
#[test]
fn init_writes_canonical_repo_config_to_kimura_toml() {
    let repo_root = unique_temp_dir("init-canonical-config");

    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    assert!(repo_root.join("kimura.toml").exists());
    assert!(!repo_root.join(".kimura.toml").exists());
}

#[test]
fn adopter_init_starts_without_default_canonical_refs() {
    let repo_root = unique_temp_dir("init-empty-canonical-refs");

    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let config = fs::read_to_string(repo_root.join("kimura.toml"))
        .expect("kimura.toml should be readable after init");
    assert!(config.contains("canonical_refs = [\n]"));

    run_ok(&repo_root, &["task", "create", "fresh", "task"]);
    let task = task_file(&repo_root, "1");
    assert!(
        string_array_at(&task, &["context", "refs"]).is_empty(),
        "new tasks should not inherit seeded placeholder refs from adopter init"
    );
}

// @verifies LIFECYCLE.INIT.REUSES_EXISTING_JJ_REPO
#[test]
fn init_reuses_existing_jj_repo() {
    let repo_root = unique_temp_dir("init-existing-jj");
    run_jj_ok(&repo_root, &["git", "init", "."]);
    write_file(&repo_root, "preexisting.txt", "seed\n");
    run_jj_ok(&repo_root, &["file", "track", "preexisting.txt"]);
    run_jj_ok(&repo_root, &["describe", "-m", "seed change"]);
    let root_before = run_jj_ok(&repo_root, &["root"]);
    let change_before = current_jj_change_id(&repo_root);

    let output = run_ok(&repo_root, &["init"]);
    assert!(output.contains("VCS: using existing jj repo"));
    assert!(repo_root.join("kimura.toml").exists());
    assert_eq!(run_jj_ok(&repo_root, &["root"]).trim(), root_before.trim());
    assert_eq!(current_jj_change_id(&repo_root), change_before);
    assert!(run_jj_ok(&repo_root, &["file", "list"]).contains("preexisting.txt"));
}

// @verifies LIFECYCLE.INIT.ADOPTS_EXISTING_GIT_REPO
#[test]
fn init_adopts_existing_git_repo_into_colocated_jj() {
    let repo_root = unique_temp_dir("init-adopt-git");
    run_git_ok(&repo_root, &["init", "."]);
    write_file(&repo_root, "tracked.txt", "seed\n");
    run_git_ok(&repo_root, &["add", "tracked.txt"]);
    run_git_ok(
        &repo_root,
        &[
            "-c",
            "user.name=Kimura Test",
            "-c",
            "user.email=kimura@example.com",
            "commit",
            "-m",
            "seed commit",
        ],
    );
    let git_root_before = run_git_ok(&repo_root, &["rev-parse", "--show-toplevel"]);
    let git_head_before = run_git_ok(&repo_root, &["rev-parse", "HEAD"]);

    let output = run_ok(&repo_root, &["init"]);
    assert!(output.contains("VCS: adopted existing git repo into colocated jj"));
    assert!(repo_root.join("kimura.toml").exists());
    assert_eq!(
        run_git_ok(&repo_root, &["rev-parse", "--show-toplevel"]).trim(),
        git_root_before.trim()
    );
    assert_eq!(
        run_git_ok(&repo_root, &["rev-parse", "HEAD"]).trim(),
        git_head_before.trim()
    );
    assert!(run_git_ok(&repo_root, &["ls-files"]).contains("tracked.txt"));
    assert_eq!(
        run_jj_ok(&repo_root, &["root"]).trim(),
        normalized_path_string(&repo_root),
        "jj root should equal the adopted git repo root after init"
    );
}

// @verifies LIFECYCLE.INIT.BOOTSTRAPS_ONLY_KIMURA_REPO_SURFACES
#[test]
fn init_does_not_scaffold_codex_plugin_or_hook_surfaces() {
    let repo_root = unique_temp_dir("init-kimura-only");

    let output = run_ok(&repo_root, &["init", "--vcs", "jj"]);
    assert!(output.contains("Initialized kimura repo:"));
    assert!(repo_root.join("kimura.toml").exists());
    assert!(repo_root.join(".kimura").exists());
    assert!(!repo_root.join(".codex").exists());
    assert!(!repo_root.join(".agents").exists());
    assert!(!repo_root.join("plugins").exists());
    assert!(!repo_root.join("hooks.json").exists());
}

// @verifies LIFECYCLE.INIT.REJECTS_NON_FILE_BOOTSTRAP_CONFLICTS
#[test]
fn init_rejects_conflicting_non_file_bootstrap_paths() {
    let repo_root = unique_temp_dir("init-non-file-conflict");
    fs::create_dir_all(repo_root.join(".kimura").join("AGENTS.md"))
        .expect("failed to create conflicting AGENTS directory");

    let output = run_err(&repo_root, &["init", "--vcs", "jj"]);
    assert!(output.contains("refusing to overwrite existing non-file path"));
    assert!(output.contains(".kimura/AGENTS.md"));
}

// @verifies LIFECYCLE.TASK_CREATE.INFERS_ACTIVE_PARENT_AND_INHERITS_CONTEXT
#[test]
fn task_create_infers_active_parent_and_inherits_parent_context() {
    let repo_root = unique_temp_dir("task-create-infers-parent");
    init_started_task(&repo_root, "1");
    set_task_context_refs(
        &repo_root,
        "1",
        vec!["fixtures/task-overview.md", "fixtures/parent-context.md"],
    );
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["parent guidance"],
        vec!["inherit parent context"],
    );

    let output = run_ok_in_active_workspace(&repo_root, &["task", "create", "child", "task"]);
    assert!(output.contains("Created task 2: child task"));

    let child = task_file(&repo_root, "2");
    assert_eq!(
        child
            .get("parent_task")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        "1"
    );
    let refs = string_array_at(&child, &["context", "refs"]);
    assert!(refs.contains(&"fixtures/task-overview.md"));
    assert!(refs.contains(&"fixtures/parent-context.md"));
    assert_eq!(
        string_array_at(&child, &["context", "guidance"]),
        vec!["parent guidance"]
    );
}

// @verifies LIFECYCLE.TASK_CREATE.ROOT_MODE_FORCES_TOP_LEVEL_TASK
#[test]
fn task_create_root_mode_forces_top_level_even_with_active_task() {
    let repo_root = unique_temp_dir("task-create-root");
    init_started_task(&repo_root, "1");
    set_task_context_refs(&repo_root, "1", vec!["fixtures/task-overview.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["parent guidance"],
        vec!["parent work"],
    );

    let output = run_ok(&repo_root, &["task", "create", "--root", "root", "task"]);
    assert!(output.contains("Created task 2: root task"));

    let root_task = task_file(&repo_root, "2");
    assert_eq!(
        root_task
            .get("parent_task")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        ""
    );
    let refs = string_array_at(&root_task, &["context", "refs"]);
    assert!(!refs.contains(&"fixtures/task-overview.md"));
    let guidance = string_array_at(&root_task, &["context", "guidance"]);
    assert!(!guidance.contains(&"parent guidance"));
}

// @verifies LIFECYCLE.TASK_CREATE.EXPLICIT_PARENT_OVERRIDES_ACTIVE_TASK
#[test]
fn task_create_explicit_parent_overrides_active_task_and_inherits_recursively() {
    let repo_root = unique_temp_dir("task-create-explicit-parent");
    init_started_task(&repo_root, "1");
    set_task_context_refs(&repo_root, "1", vec!["fixtures/task-overview.md"]);
    set_task_guidance_and_planned_work(&repo_root, "1", vec!["parent work"], vec!["root guidance"]);

    run_ok_in_active_workspace(&repo_root, &["task", "create", "child"]);
    let mut child = task_file(&repo_root, "2");
    child["context"]["refs"] = Value::Array(vec![
        Value::String("fixtures/task-overview.md".to_string()),
        Value::String("fixtures/child-context.md".to_string()),
    ]);
    child["context"]["guidance"] = Value::Array(vec![
        Value::String("root guidance".to_string()),
        Value::String("child guidance".to_string()),
    ]);
    write_task_file(&repo_root, "2", &child);

    let output = run_ok(
        &repo_root,
        &["task", "create", "--parent", "2", "grandchild"],
    );
    assert!(output.contains("Created task 3: grandchild"));

    let grandchild = task_file(&repo_root, "3");
    assert_eq!(grandchild["parent_task"].as_str().unwrap_or_default(), "2");
    let refs = string_array_at(&grandchild, &["context", "refs"]);
    assert!(refs.contains(&"fixtures/task-overview.md"));
    assert!(refs.contains(&"fixtures/child-context.md"));
    assert_eq!(
        string_array_at(&grandchild, &["context", "guidance"]),
        vec!["root guidance", "child guidance"]
    );
}

// @verifies LIFECYCLE.TASK_CONTRACT.UNSTARTED_TASKS_ALLOW_CONTRACT_EDITS
#[test]
fn unstarted_tasks_allow_contract_edits_before_first_start() {
    let repo_root = unique_temp_dir("task-contract-edit-before-start");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    run_ok(&repo_root, &["task", "create", "draft", "task"]);

    let mut task = task_file(&repo_root, "1");
    task.as_table_mut()
        .expect("task root should be a TOML table")
        .insert(
            "description".to_string(),
            Value::String("edited before start".to_string()),
        );
    write_task_file(&repo_root, "1", &task);

    let output = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(output.contains("edited before start"));
}

fn init_repo_with_agented_template() -> std::path::PathBuf {
    let repo_root = unique_temp_dir("task-template-work-review");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    write_template(
        &repo_root,
        "agented",
        r#"
description = "template seeded"

[work]
preset = "codex-work"

[review]
preset = "editor"
"#,
    );

    run_ok(
        &repo_root,
        &["task", "create", "--template", "agented", "agented", "task"],
    );
    repo_root
}

// @verifies TASK_LAUNCH.CONFIG.TEMPLATES_CAN_SEED_WORK_AND_REVIEW_CONFIG
#[test]
fn templates_can_seed_work_and_review_config() {
    let repo_root = init_repo_with_agented_template();
    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["work"]["preset"].as_str().unwrap_or_default(),
        "codex-work"
    );
    assert_eq!(
        task["review"]["preset"].as_str().unwrap_or_default(),
        "editor"
    );
}

// @verifies LIFECYCLE.TASK_CONTRACT.TEMPLATE_DERIVED_WORK_AND_REVIEW_CONFIG_REMAIN_EDITABLE_UNTIL_START
#[test]
fn template_seeded_work_and_review_config_remain_editable_until_start() {
    let repo_root = init_repo_with_agented_template();
    let task = task_file(&repo_root, "1");
    let mut rewritten = task.clone();
    rewritten["work"]["preset"] = Value::String("shell".to_string());
    rewritten["review"]["preset"] = Value::String("codex-review".to_string());
    write_task_file(&repo_root, "1", &rewritten);

    let updated = task_file(&repo_root, "1");
    assert_eq!(
        updated["work"]["preset"].as_str().unwrap_or_default(),
        "shell"
    );
    assert_eq!(
        updated["review"]["preset"].as_str().unwrap_or_default(),
        "codex-review"
    );
}

// @verifies LIFECYCLE.TASK_CREATE.DEFAULT_TEMPLATE_PRECEDES_EXPLICIT_TEMPLATE
#[test]
fn task_create_applies_default_template_then_explicit_template_overlay() {
    let repo_root = unique_temp_dir("task-create-template-overlay");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    write_template(
        &repo_root,
        "default",
        r#"
description = "default description"
planned_work = ["default work"]

[context]
refs = ["fixtures/default-context.md"]
guidance = ["default guidance"]

[[acceptance]]
id = "check"
type = "check"
description = "run tests"
command = "cargo test"
"#,
    );
    write_template(
        &repo_root,
        "focused",
        r#"
description = "focused description"

[context]
guidance = ["focused guidance"]
"#,
    );

    let output = run_ok(
        &repo_root,
        &[
            "task",
            "create",
            "--root",
            "--template",
            "focused",
            "templated",
            "task",
        ],
    );
    assert!(output.contains("Created task 1: templated task"));

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["description"].as_str().unwrap_or_default(),
        "focused description"
    );
    assert_eq!(
        task["planned_work"]
            .as_array()
            .expect("planned work should exist")
            .iter()
            .map(|value| value.as_str().unwrap_or_default())
            .collect::<Vec<_>>(),
        vec!["default work"]
    );
    assert_eq!(
        task["context"]["refs"]
            .as_array()
            .expect("context refs should exist")
            .iter()
            .map(|value| value.as_str().unwrap_or_default())
            .collect::<Vec<_>>(),
        vec!["fixtures/default-context.md"]
    );
    assert_eq!(
        task["context"]["guidance"]
            .as_array()
            .expect("context guidance should exist")
            .iter()
            .map(|value| value.as_str().unwrap_or_default())
            .collect::<Vec<_>>(),
        vec!["focused guidance"]
    );
    assert_eq!(
        task["acceptance"]
            .as_array()
            .expect("acceptance contract should exist")
            .len(),
        1
    );
}

// @verifies TASK_LAUNCH.CONFIG.REPO_DEFAULTS_CAN_SEED_WORK_AND_REVIEW_PRESETS
#[test]
fn repo_defaults_can_seed_work_and_review_presets() {
    let repo_root = unique_temp_dir("task-create-repo-launch-defaults");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let config_path = repo_root.join("kimura.toml");
    let config = fs::read_to_string(&config_path).expect("read config");
    let rewritten = config
        .replace("work_preset = \"\"", "work_preset = \"shell\"")
        .replace("review_preset = \"\"", "review_preset = \"editor\"");
    fs::write(&config_path, rewritten).expect("write config");

    let output = run_ok(&repo_root, &["task", "create", "--root", "seeded", "task"]);
    assert!(output.contains("Created task 1: seeded task"));

    let task = task_file(&repo_root, "1");
    assert_eq!(task["work"]["preset"].as_str().unwrap_or_default(), "shell");
    assert_eq!(
        task["review"]["preset"].as_str().unwrap_or_default(),
        "editor"
    );
}

// @verifies TASK_LAUNCH.CONFIG.REPO_DEFAULTS_CAN_SEED_WORK_AND_REVIEW_TASK_ENVIRONMENT_POLICIES
#[test]
fn repo_defaults_can_seed_work_and_review_task_environment_policies() {
    let repo_root = unique_temp_dir("task-create-repo-policy-defaults");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let config_path = repo_root.join("kimura.toml");
    let config = fs::read_to_string(&config_path).expect("read config");
    let rewritten = config
        .replace(
            "work_task_environment_policy = \"\"",
            "work_task_environment_policy = \"same-machine-work\"",
        )
        .replace(
            "review_task_environment_policy = \"\"",
            "review_task_environment_policy = \"privileged-review\"",
        );
    fs::write(&config_path, rewritten).expect("write config");

    let output = run_ok(&repo_root, &["task", "create", "--root", "seeded", "task"]);
    assert!(output.contains("Created task 1: seeded task"));

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["work"]["task_environment_policy"]
            .as_str()
            .unwrap_or_default(),
        "same-machine-work"
    );
    assert_eq!(
        task["review"]["task_environment_policy"]
            .as_str()
            .unwrap_or_default(),
        "privileged-review"
    );
}

// @verifies TASK_LAUNCH.CONFIG.TEMPLATES_CAN_SEED_WORK_AND_REVIEW_TASK_ENVIRONMENT_POLICIES
#[test]
fn templates_can_seed_work_and_review_task_environment_policies() {
    let repo_root = unique_temp_dir("task-create-template-policy-defaults");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    write_template(
        &repo_root,
        "policy",
        r#"
[work]
task_environment_policy = "same-machine-work"

[review]
task_environment_policy = "privileged-review"
"#,
    );

    let output = run_ok(
        &repo_root,
        &[
            "task",
            "create",
            "--root",
            "--template",
            "policy",
            "seeded",
            "task",
        ],
    );
    assert!(output.contains("Created task 1: seeded task"));

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["work"]["task_environment_policy"]
            .as_str()
            .unwrap_or_default(),
        "same-machine-work"
    );
    assert_eq!(
        task["review"]["task_environment_policy"]
            .as_str()
            .unwrap_or_default(),
        "privileged-review"
    );
}

#[test]
fn policy_only_templates_preserve_inherited_launch_presets() {
    let repo_root = unique_temp_dir("task-create-template-policy-keeps-preset");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let config = std::fs::read_to_string(repo_root.join("kimura.toml")).expect("repo config");
    std::fs::write(
        repo_root.join("kimura.toml"),
        config
            .replace("work_preset = \"\"", "work_preset = \"shell\"")
            .replace("review_preset = \"\"", "review_preset = \"editor\""),
    )
    .expect("rewrite repo config");

    write_template(
        &repo_root,
        "policy-only",
        r#"
[work]
task_environment_policy = "same-machine-work"

[review]
task_environment_policy = "privileged-review"
"#,
    );

    let output = run_ok(
        &repo_root,
        &[
            "task",
            "create",
            "--root",
            "--template",
            "policy-only",
            "policy",
            "merge",
        ],
    );
    assert!(output.contains("Created task 1: policy merge"));

    let task = task_file(&repo_root, "1");
    let work = task
        .get("work")
        .and_then(Value::as_table)
        .expect("work table");
    let review = task
        .get("review")
        .and_then(Value::as_table)
        .expect("review table");
    assert_eq!(
        work.get("preset")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        "shell"
    );
    assert_eq!(
        review
            .get("preset")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        "editor"
    );
    assert_eq!(
        work.get("task_environment_policy")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        "same-machine-work"
    );
    assert_eq!(
        review
            .get("task_environment_policy")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        "privileged-review"
    );
}

// @verifies LIFECYCLE.TASK_START.CHILD_TASK_HOME_STARTS_FROM_PARENT_CHANGE
#[test]
fn child_task_start_seeds_the_task_home_from_the_parent_change() {
    let repo_root = unique_temp_dir("task-start-child-from-parent");
    init_started_task(&repo_root, "1");
    let parent_home = managed_workspace_path(&repo_root, "1");
    write_file(&parent_home, "parent-only.txt", "parent baseline\n");
    establish_jj_baseline_in(&parent_home, &["parent-only.txt"]);

    let output = run_ok_in_active_workspace(&repo_root, &["task", "create", "child", "task"]);
    assert!(output.contains("Created task 2: child task"));

    let (child_home, _) = bind_task_to_managed_home(&repo_root, "2");
    assert_eq!(
        fs::read_to_string(child_home.join("parent-only.txt"))
            .expect("failed to read child task seeded file"),
        "parent baseline\n"
    );
}

// @verifies LIFECYCLE.TASK_START.PARALLEL_CHILD_STARTS_YIELD_USABLE_CHILD_WORKSPACES
#[test]
fn child_starts_from_unstarted_parent_seed_directly_from_repo_base() {
    let repo_root = unique_temp_dir("parallel-child-starts");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    write_file(&repo_root, "seed.txt", "repo baseline\n");
    establish_jj_baseline(&repo_root, &["seed.txt"]);
    run_ok(&repo_root, &["task", "create", "parent", "task"]);
    for title in ["child two", "child three", "child four", "child five"] {
        run_ok(&repo_root, &["task", "create", "--parent", "1", title]);
    }

    assert!(!managed_workspace_path(&repo_root, "1").exists());

    let barrier = Arc::new(Barrier::new(5));
    let mut joins = Vec::new();
    for task_id in ["2", "3", "4", "5"] {
        let barrier = Arc::clone(&barrier);
        let repo_root = repo_root.clone();
        let task_id = task_id.to_string();
        joins.push(thread::spawn(move || {
            let mut command = Command::new(binary_path());
            command
                .current_dir(&repo_root)
                .args(["task", "start", &task_id]);
            apply_test_session_env(&mut command, &repo_root);
            barrier.wait();
            command
                .output()
                .unwrap_or_else(|err| panic!("failed to start task {}: {err}", task_id))
        }));
    }

    barrier.wait();

    for (task_id, output) in ["2", "3", "4", "5"].into_iter().zip(joins) {
        let output = output.join().expect("parallel start thread panicked");
        assert!(
            output.status.success(),
            "parallel start for task {} failed:\n{}",
            task_id,
            combined_output(&output)
        );
        assert!(combined_output(&output).contains(&format!(
            "Started task {task_id} in workspace task-{task_id}"
        )));
    }

    assert!(!managed_workspace_path(&repo_root, "1").exists());
    for task_id in ["2", "3", "4", "5"] {
        let workspace_root = managed_workspace_path(&repo_root, task_id);
        assert!(workspace_root.exists());
        assert_eq!(
            fs::read_to_string(workspace_root.join("seed.txt")).expect("seeded repo baseline"),
            "repo baseline\n"
        );
        let task = task_file(&repo_root, task_id);
        assert_eq!(
            task["jj"]["workspace"].as_str().unwrap_or_default(),
            format!("task-{task_id}")
        );
    }
}
