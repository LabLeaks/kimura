mod common;

use std::path::PathBuf;

use common::*;
use toml::map::Map;

fn session_credential_path(output: &str) -> String {
    output
        .lines()
        .find_map(|line| line.strip_prefix("Session credential path: "))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| panic!("missing session credential path in output:\n{output}"))
}

// @verifies LOCAL.DO_TRY.ARCHIVED_TRY_PROMOTION_RESTORES_CONTENT
#[test]
fn archived_try_promotion_restores_archived_content_and_updates_task_binding() {
    let repo_root = unique_temp_dir("archived-try");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["try", "alpha", "path"]);
    write_file(&repo_root, "trial.txt", "alpha try\n");

    let second_try = run_ok(&repo_root, &["try", "beta", "path"]);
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

    write_file(&repo_root, "trial.txt", "beta try\n");
    let output = run_ok(&repo_root, &["do", "--try", "1"]);
    assert!(output.contains("Local retrieval packet"));
    assert!(output.contains("Local intent: alpha path"));

    assert_eq!(read_file(&repo_root, "trial.txt"), "alpha try\n");
    assert_eq!(
        task_change_id(&repo_root, "1"),
        current_jj_change_id(&repo_root)
    );

    run_ok(&repo_root, &["done"]);
    assert!(!repo_root
        .join(".kimura")
        .join("runtime")
        .join("local")
        .join("default.toml")
        .exists());
}

// @verifies LOCAL.DO.FROM_ACTIVE_TRY_RESETS_TO_ORIGIN
#[test]
fn do_from_active_try_archives_current_try_and_resets_to_origin() {
    let repo_root = unique_temp_dir("do-from-try");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["try", "speculative", "path"]);
    let local_state = std::fs::read_to_string(local_state_path(&repo_root, "default"))
        .expect("failed to read local runtime state")
        .parse::<Value>()
        .expect("failed to parse local runtime state");
    let try_origin_commit_id = local_state["try_origin_commit_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    write_file(&repo_root, "trial.txt", "speculative try\n");

    let output = run_ok(&repo_root, &["do", "linear", "path"]);
    assert!(output.contains("Archived try: 1"));
    assert!(output.contains("Local retrieval packet"));
    assert!(output.contains("Local intent: linear path"));
    assert!(output.contains("Active local mode: do"));

    assert!(
        !repo_root.join("trial.txt").exists(),
        "do from try should reset the working copy to the try origin"
    );
    assert_eq!(
        run_jj_ok(
            &repo_root,
            &["log", "-r", "parents(@)", "--no-graph", "-T", "commit_id"]
        )
        .trim(),
        try_origin_commit_id
    );
    assert_eq!(
        task_change_id(&repo_root, "1"),
        current_jj_change_id(&repo_root)
    );
}

// @verifies LOCAL.TRY.IDS_ARE_MONOTONIC_PER_TASK
#[test]
fn try_ids_are_monotonic_and_scoped_per_task() {
    let repo_root = unique_temp_dir("try-ids");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["try", "one"]);
    write_file(&repo_root, "trial.txt", "one\n");
    run_ok(&repo_root, &["try", "two"]);
    write_file(&repo_root, "trial.txt", "two\n");
    run_ok(&repo_root, &["try", "three"]);

    let task_one = task_file(&repo_root, "1");
    let archived_tries = task_one["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array");
    assert_eq!(archived_tries.len(), 2);
    assert_eq!(archived_tries[0]["id"].as_str().unwrap_or_default(), "1");
    assert_eq!(archived_tries[1]["id"].as_str().unwrap_or_default(), "2");
    let task_show = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(task_show.contains("Archived tries: 2"));

    run_ok(&repo_root, &["do", "--this"]);
    run_ok(&repo_root, &["done"]);

    run_ok(
        &repo_root,
        &["task", "create", "second", "task", "--no-parent"],
    );
    run_ok(&repo_root, &["task", "pause", "1"]);
    write_workspace_task_id(&repo_root, "default", "");
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["try", "second-one"]);
    write_file(&repo_root, "second.txt", "task two\n");
    run_ok(&repo_root, &["try", "second-two"]);

    let task_two = task_file(&repo_root, "2");
    let archived_tries = task_two["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array");
    assert_eq!(archived_tries.len(), 1);
    assert_eq!(archived_tries[0]["id"].as_str().unwrap_or_default(), "1");
}

// @verifies RETRIEVAL.DO_PACKET_INCLUDES_TASK_CONTEXT_AND_INTENT
#[test]
fn do_emits_retrieval_packet_with_task_context_and_intent() {
    let repo_root = unique_temp_dir("retrieval-packet");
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
            Value::String("README.md".to_string()),
            Value::String("docs/change-model.md".to_string()),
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

    let output = run_ok(&repo_root, &["do", "refine", "retrieval", "contract"]);
    assert!(output.contains("Local retrieval packet"));
    assert!(output.contains("Task: 1 spec task"));
    assert!(output.contains("Local intent: refine retrieval contract"));
    assert!(output.contains("Task description:"));
    assert!(output.contains("- Task-level description"));
    assert!(output.contains("Planned work:"));
    assert!(output.contains("- touch parser"));
    assert!(output.contains("- update tests"));
    assert!(output.contains("Context refs:"));
    assert!(output.contains("- README.md"));
    assert!(output.contains("- docs/change-model.md"));
    assert!(output.contains("Context guidance:"));
    assert!(output.contains("- Prefer thin jj wrappers"));
    assert!(output.contains("- Keep output machine-readable"));
}

// @verifies LIFECYCLE.TASK_START.NON_HOME_WORKSPACE_CREATES_DEDICATED_TASK_HOME
#[test]
fn task_start_from_non_home_workspace_creates_dedicated_task_home() {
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

    let create_output = run_ok_in(
        &sibling,
        &["task", "create", "workspace", "two", "--no-parent"],
    );
    assert!(create_output.contains("Created task 2: workspace two"));

    let start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    assert!(start_output.contains("Started task 2 in workspace task-2"));
    assert!(start_output.contains("Workspace root:"));
    assert!(start_output.contains("Session credential path:"));
    assert!(start_output.contains("Workspace: task-2"));

    let sibling_status = run_ok_in(&sibling, &["task", "status"]);
    assert!(sibling_status.contains("No active kimura task for workspace: sibling"));

    let task_home = managed_workspace_path(&repo_root, "2");
    assert!(task_home.exists());

    let home_status = run_ok_in(&task_home, &["task", "status"]);
    assert!(home_status.contains("Workspace: task-2"));
    assert!(home_status.contains("Active task: 2"));

    let default_status = run_ok(&repo_root, &["task", "status"]);
    assert!(default_status.contains("Workspace: default"));
    assert!(default_status.contains("Paused task: 1"));

    let task_two = task_file(&repo_root, "2");
    assert_eq!(
        task_two["jj"]["workspace"].as_str().unwrap_or_default(),
        "task-2"
    );
}

// @verifies LIFECYCLE.TASK_START.REUSES_EXISTING_TASK_HOME
#[test]
fn task_start_reuses_existing_task_home_instead_of_rebinding_current_workspace() {
    let repo_root = unique_temp_dir("workspace-rebind-exclusive");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "default", "workspace"]);

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );

    let start_output = run_ok_in(&sibling, &["task", "start", "1"]);
    assert!(start_output.contains("Started task 1 in workspace default"));
    assert!(start_output.contains("Workspace root:"));
    assert!(start_output.contains("Session credential path:"));

    let default_status = run_ok(&repo_root, &["task", "status"]);
    assert!(default_status.contains("Workspace: default"));
    assert!(default_status.contains("Active task: 1"));

    let sibling_status = run_ok_in(&sibling, &["task", "status"]);
    assert!(sibling_status.contains("No active kimura task for workspace: sibling"));

    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "default")),
        "1"
    );
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "sibling")),
        ""
    );

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["jj"]["workspace"].as_str().unwrap_or_default(),
        "default"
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
    assert!(output.contains("Workspace: default"));
    assert!(output.contains("Change: "));
}

// @verifies TASK_WORKSPACE.CREDENTIALS.AUTO_RESOLVE_FROM_USER_LOCAL_STATE
#[test]
fn do_auto_resolves_current_session_authority_from_xdg_state() {
    let repo_root = unique_temp_dir("do-auto-resolves-session");
    init_started_task(&repo_root, "1");

    let output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["do", "auto", "resolved"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    ));
    assert!(output.contains("Started active do"));
    assert!(output.contains("Local retrieval packet"));
}

// @verifies TASK_WORKSPACE.CREDENTIALS.IMPLICIT_SESSION_AUTHORITY
#[test]
fn task_start_establishes_implicit_session_authority_for_follow_on_do() {
    let repo_root = unique_temp_dir("task-start-implicit-session-authority");
    init_started_task(&repo_root, "1");

    let output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["do", "implicit", "authority"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    ));
    assert!(output.contains("Started active do"));
}

// @verifies TASK_WORKSPACE.CREDENTIALS.LIVE_AUTHORITY_LIVES_IN_USER_LOCAL_XDG_STATE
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
}

// @verifies TASK_WORKSPACE.CREDENTIALS.DISTINCT_FROM_REVIEW_SIGNOFF_SECRET
#[test]
fn task_workspace_session_authority_is_distinct_from_review_signoff_secret() {
    let repo_root = unique_temp_dir("task-workspace-vs-signoff-secret");
    init_started_task(&repo_root, "1");

    let start_output = run_ok(&repo_root, &["task", "start", "1"]);
    let session_credential_path = PathBuf::from(session_credential_path(&start_output));
    let review_secret_path = signoff_secret_path(&repo_root);

    assert!(session_credential_path.exists());
    assert!(!review_secret_path.exists());
    assert_ne!(session_credential_path, review_secret_path);

    let output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["do", "ordinary", "authority"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    ));
    assert!(output.contains("Started active do"));
}

// @verifies LOCAL.DONE.RECORDS_DURABLE_CHECKPOINT
#[test]
fn done_records_durable_checkpoint_and_keeps_task_open() {
    let repo_root = unique_temp_dir("done-checkpoint");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["do", "checkpoint", "contract"]);
    write_file(&repo_root, "checkpoint.txt", "checkpointed\n");

    let done_output = run_ok(&repo_root, &["done"]);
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
        "default"
    );
    assert_eq!(
        checkpoint["change_id"].as_str().unwrap_or_default(),
        task_change_id(&repo_root, "1")
    );
    assert!(!checkpoint["recorded_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());

    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "default")),
        "1"
    );
    let reopened_do = run_ok(&repo_root, &["do", "second", "checkpoint"]);
    assert!(reopened_do.contains("Started active do"));
    assert!(reopened_do.contains("Local retrieval packet"));

    let task_show = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(task_show.contains("Do checkpoints: 1"));
    assert!(task_show.contains("Latest do checkpoint:"));
    assert!(task_show.contains("- description: checkpoint contract"));

    run_ok(&repo_root, &["done"]);
}

// @verifies LOCAL.DONE.PRESERVES_TASK_WORKSPACE_LEASE
#[test]
fn done_preserves_task_workspace_authority_for_follow_on_work() {
    let repo_root = unique_temp_dir("done-preserves-task-workspace-authority");
    init_started_task(&repo_root, "1");

    let credential_path =
        session_credential_for_workspace(&repo_root).expect("expected active session credential");
    run_ok(&repo_root, &["do", "checkpoint", "contract"]);
    run_ok(&repo_root, &["done"]);

    assert!(
        credential_path.exists(),
        "done should preserve the active task-workspace credential"
    );
    assert!(
        !lease_state_path(&repo_root, "default").exists(),
        "done should clear only the active local authorization"
    );
    let reopened = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["do", "second", "checkpoint"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    ));
    assert!(reopened.contains("Started active do"));
    assert!(reopened.contains("Local retrieval packet"));
}

// @verifies LOCAL.DO.REQUIRES_ACTIVE_SESSION_CREDENTIAL
#[test]
fn do_requires_active_session_credential() {
    let repo_root = unique_temp_dir("do-requires-session-credential");
    init_started_task(&repo_root, "1");

    let output = run_err_with_owned_env(
        &repo_root,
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

// @verifies TASK_WORKSPACE.CREDENTIALS.BIND_TO_TASK_WORKSPACE_SCOPE
#[test]
fn do_rejects_session_credentials_from_other_task_workspaces_or_repos() {
    let repo_root = unique_temp_dir("credential-scope");
    init_started_task(&repo_root, "1");

    let _ = run_ok(&repo_root, &["task", "start", "1"]);

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(
        &sibling,
        &["task", "create", "workspace", "two", "--no-parent"],
    );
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
    let resume_output = run_ok(&repo_root, &["task", "resume", "1"]);
    let resumed_default_credential_path = session_credential_path(&resume_output);

    let wrong_workspace = run_err_with_owned_env(
        &repo_root,
        &["do", "wrong", "workspace", "credential"],
        &[(
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            copied_sibling_credential_path.display().to_string(),
        )],
    );
    assert!(wrong_workspace.contains(
        "task-workspace session credential does not match workspace/task context: default"
    ));

    let other_repo = unique_temp_dir("credential-scope-other-repo");
    init_started_task(&other_repo, "1");
    let wrong_repo = run_err_with_owned_env(
        &other_repo,
        &["do", "wrong", "repo", "credential"],
        &[
            (
                "XDG_STATE_HOME".to_string(),
                signoff_state_home(&repo_root).display().to_string(),
            ),
            (
                "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
                resumed_default_credential_path,
            ),
        ],
    );
    assert!(wrong_repo.contains(
        "task-workspace session credential does not match workspace/task context: default"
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
    run_ok_in(
        &sibling,
        &["task", "create", "workspace", "two", "--no-parent"],
    );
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
        !lease_state_path(&repo_root, "task-2").exists(),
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

// @verifies WATCH.LEASE_GIVEUP_REQUIRES_SIGNED_TRANSITION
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
    run_ok_in(
        &sibling,
        &["task", "create", "workspace", "two", "--no-parent"],
    );
    let sibling_start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    let copied_sibling_credential_path = repo_root.join("copied-sibling-pause-credential.json");
    std::fs::copy(
        session_credential_path(&sibling_start_output),
        &copied_sibling_credential_path,
    )
    .expect("failed to copy sibling credential for pause mismatch test");
    let _ = run_ok(&repo_root, &["task", "resume", "1"]);

    let output = run_err_with_owned_env(
        &repo_root,
        &["task", "pause", "1"],
        &[(
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            copied_sibling_credential_path.display().to_string(),
        )],
    );
    assert!(output.contains(
        "task-workspace session credential does not match workspace/task context: default"
    ));
}

// @verifies LIFECYCLE.TASK_START.REJECTS_PAUSED_TASKS_WITH_RESUME_GUIDANCE
#[test]
fn task_start_rejects_paused_tasks_with_resume_guidance() {
    let repo_root = unique_temp_dir("task-start-rejects-paused");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["task", "pause", "1"]);

    let output = run_err(&repo_root, &["task", "start", "1"]);
    assert!(output.contains("Task 1 is paused in workspace default"));
    assert!(output.contains("kimura task resume 1"));
}

// @verifies LIFECYCLE.TASK_START.ACQUIRES_TASK_WORKSPACE_LEASE
#[test]
fn task_start_records_the_active_task_workspace_lease() {
    let repo_root = unique_temp_dir("task-start-acquires-lease");
    init_started_task(&repo_root, "1");

    let active_lease_path = active_task_workspace_lease_path(&repo_root);
    assert!(active_lease_path.exists());

    let raw = std::fs::read_to_string(&active_lease_path).unwrap_or_else(|err| {
        panic!(
            "failed to read active lease {}: {err}",
            active_lease_path.display()
        )
    });
    let value = serde_json::from_str::<JsonValue>(&raw).unwrap_or_else(|err| {
        panic!(
            "failed to parse active lease {}: {err}",
            active_lease_path.display()
        )
    });
    assert_eq!(value["task_id"].as_str().unwrap_or_default(), "1");
    assert_eq!(value["workspace"].as_str().unwrap_or_default(), "default");
    assert_eq!(
        value["repo_root"].as_str().unwrap_or_default(),
        normalized_path_string(&repo_root)
    );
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
    assert!(resume_output.contains("Resumed task 1 in workspace default"));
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
    run_ok_in(
        &sibling,
        &["task", "create", "workspace", "two", "--no-parent"],
    );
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

// @verifies LIFECYCLE.TASK_RESUME.ACQUIRES_TASK_WORKSPACE_LEASE
#[test]
fn task_resume_records_the_active_task_workspace_lease() {
    let repo_root = unique_temp_dir("task-resume-acquires-lease");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["task", "pause", "1"]);

    let resume_output = run_ok(&repo_root, &["task", "resume", "1"]);
    assert!(resume_output.contains("Resumed task 1 in workspace default"));

    let active_lease_path = active_task_workspace_lease_path(&repo_root);
    let raw = std::fs::read_to_string(&active_lease_path).unwrap_or_else(|err| {
        panic!(
            "failed to read active lease {}: {err}",
            active_lease_path.display()
        )
    });
    let value = serde_json::from_str::<JsonValue>(&raw).unwrap_or_else(|err| {
        panic!(
            "failed to parse active lease {}: {err}",
            active_lease_path.display()
        )
    });
    assert_eq!(value["task_id"].as_str().unwrap_or_default(), "1");
    assert_eq!(value["workspace"].as_str().unwrap_or_default(), "default");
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

// @verifies TASK_WORKSPACE.CREDENTIALS.PAUSE_OR_RESUME_ROTATES_SESSION_AUTHORITY
#[test]
fn pause_and_resume_rotate_task_workspace_session_authority() {
    let repo_root = unique_temp_dir("pause-resume-rotates-authority");
    init_started_task(&repo_root, "1");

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

    let do_output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["do", "post", "resume"],
        &[("KIMURA_SESSION_CREDENTIAL_PATH".to_string(), String::new())],
    ));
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
    assert!(output.contains("Resumed task 1 in workspace default"));
    let resumed_credential = PathBuf::from(session_credential_path(&output));
    assert_ne!(resumed_credential, original_credential);
    assert!(resumed_credential.exists());
}

// @verifies LIFECYCLE.TASK_VIEW.PAUSED_TASK_MESSAGE
#[test]
fn task_status_renders_paused_task_instead_of_no_active_message() {
    let repo_root = unique_temp_dir("paused-task-status");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["task", "pause", "1"]);

    let status = run_ok(&repo_root, &["task", "status"]);
    assert!(status.contains("Workspace: default"));
    assert!(status.contains("Paused task: 1"));
    assert!(!status.contains("No active kimura task for workspace: default"));
}

// @verifies WATCH.SWITCHING_TASK_AUTO_PAUSES_PRIOR_LEASE
#[test]
fn starting_a_different_task_auto_pauses_the_prior_idle_task_workspace() {
    let repo_root = unique_temp_dir("switch-auto-pauses-prior");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(
        &sibling,
        &["task", "create", "workspace", "two", "--no-parent"],
    );

    let start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    assert!(start_output.contains("Started task 2 in workspace task-2"));
    assert!(workspace_paused(&repo_root, "default"));
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "default")),
        "1"
    );

    let default_status = run_ok(&repo_root, &["task", "status"]);
    assert!(default_status.contains("Paused task: 1"));

    let task_two_home = managed_workspace_path(&repo_root, "2");
    let task_two_status = run_ok_in(&task_two_home, &["task", "status"]);
    assert!(task_two_status.contains("Active task: 2"));
}

// @verifies WATCH.SWITCHING_TASK_REJECTS_PRIOR_ACTIVE_LOCAL_EXECUTION
#[test]
fn switching_tasks_rejects_when_the_prior_task_has_active_local_execution() {
    let repo_root = unique_temp_dir("switch-rejects-active-local");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "active", "work"]);

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );
    run_ok_in(
        &sibling,
        &["task", "create", "workspace", "two", "--no-parent"],
    );

    let output = run_err_in(&sibling, &["task", "start", "2"]);
    assert!(output.contains("cannot switch away from task 1 in workspace default"));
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
    run_ok_in(
        &sibling,
        &["task", "create", "workspace", "two", "--no-parent"],
    );
    run_ok_in(&sibling, &["task", "start", "2"]);

    let task_two_home = managed_workspace_path(&repo_root, "2");
    assert_ne!(workspace_mode(&task_two_home), 0o000);

    run_ok_in(&task_two_home, &["task", "pause", "2"]);
    assert_eq!(workspace_mode(&task_two_home), 0o000);

    run_ok(&repo_root, &["task", "resume", "2"]);
    assert_ne!(workspace_mode(&task_two_home), 0o000);
}
