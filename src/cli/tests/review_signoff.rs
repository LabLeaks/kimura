// @fileimplements KIMURA.TESTS.ACCEPTANCE
mod common;

use common::*;
use std::process::Command;
use toml::Value as TomlValue;

fn current_git_commit(repo_root: &std::path::Path) -> String {
    let output = Command::new("git")
        .current_dir(repo_root)
        .args(["rev-parse", "--verify", "HEAD"])
        .output()
        .unwrap_or_else(|err| {
            panic!(
                "failed to run git rev-parse in {}: {err}",
                repo_root.display()
            )
        });
    if output.status.success() {
        return String::from_utf8_lossy(&output.stdout).trim().to_string();
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Needed a single revision")
            || stderr.contains("unknown revision")
            || stderr.contains("ambiguous argument 'HEAD'")
            || stderr.contains("bad revision 'HEAD'"),
        "{}",
        combined_output(&output)
    );
    String::new()
}

fn create_empty_git_commit(cwd: &std::path::Path, message: &str) {
    let output = Command::new("git")
        .current_dir(cwd)
        .env("GIT_AUTHOR_NAME", "Kimura Test")
        .env("GIT_AUTHOR_EMAIL", "kimura-test@example.com")
        .env("GIT_COMMITTER_NAME", "Kimura Test")
        .env("GIT_COMMITTER_EMAIL", "kimura-test@example.com")
        .args(["commit", "--allow-empty", "-m", message])
        .output()
        .unwrap_or_else(|err| panic!("failed to run git commit in {}: {err}", cwd.display()));
    assert!(output.status.success(), "{}", combined_output(&output));
}

fn move_to_new_jj_change(cwd: &std::path::Path, message: &str) {
    let output = Command::new("jj")
        .current_dir(cwd)
        .args(["new", "-m", message])
        .output()
        .unwrap_or_else(|err| panic!("failed to run jj new in {}: {err}", cwd.display()));
    assert!(output.status.success(), "{}", combined_output(&output));
}

fn assert_started_task_contract_mutation_is_rejected(repo_root: &std::path::Path) {
    let mut task = task_file(repo_root, "1");
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "description".to_string(),
        TomlValue::String("tampered task contract".to_string()),
    );
    let path = repo_root.join(".kimura").join("tasks").join("1.toml");
    clear_repo_control_plane_permission_friction_for_test(repo_root);
    std::fs::write(&path, task.to_string())
        .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", path.display()));

    let output = run_err(repo_root, &["task", "show", "1"]);
    assert!(output.contains("task contract mutated after start: 1"));
}

// @verifies REVIEW.IMMUTABLE_TASK_CONTRACT_MUTATION_IS_REJECTED
#[test]
fn frozen_task_contract_mutation_is_rejected() {
    let repo_root = unique_temp_dir("task-contract-mutation");
    init_started_task(&repo_root, "1");
    assert_started_task_contract_mutation_is_rejected(&repo_root);
}

// @verifies LIFECYCLE.TASK_CONTRACT.FIRST_START_FREEZES_TASK_CONTRACT
#[test]
fn first_start_freezes_the_task_contract() {
    let repo_root = unique_temp_dir("task-contract-freezes-on-start");
    init_started_task(&repo_root, "1");
    assert_started_task_contract_mutation_is_rejected(&repo_root);
}

fn install_review_item(repo_root: &std::path::Path) {
    set_task_context_refs(repo_root, "1", vec!["README.md"]);
    set_task_guidance_and_planned_work(
        repo_root,
        "1",
        vec!["compare against README contract"],
        vec!["update implementation", "re-run audit"],
    );
    set_task_acceptance(
        repo_root,
        "1",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("review".to_string())),
                ("type".to_string(), TomlValue::String("review".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    TomlValue::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );
}

fn install_review_item_without_context_refs(repo_root: &std::path::Path) {
    set_task_context_refs(repo_root, "1", vec![]);
    set_task_guidance_and_planned_work(
        repo_root,
        "1",
        vec!["compare against direct task state"],
        vec!["update implementation", "re-run audit"],
    );
    set_task_acceptance(
        repo_root,
        "1",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("review".to_string())),
                ("type".to_string(), TomlValue::String("review".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    TomlValue::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );
}

// @verifies LIFECYCLE.TASK_CHECK.MATERIALIZES_REVISION_PACKET_FOR_NEXT_ATTEMPT
#[test]
fn task_check_materializes_revision_packet_for_next_attempt() {
    let repo_root = unique_temp_dir("task-check-revision-packet");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("check".to_string())),
                ("type".to_string(), TomlValue::String("check".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("failing check".to_string()),
                ),
                (
                    "command".to_string(),
                    TomlValue::String("exit 7".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_err(&repo_root, &["task", "check", "1"]);
    let packet = output
        .lines()
        .find_map(|line| line.strip_prefix("Revision packet: "))
        .expect("missing revision packet line");
    assert!(
        std::path::Path::new(packet).exists(),
        "missing revision packet:\n{output}"
    );
    let contents = std::fs::read_to_string(packet).expect("read revision packet");
    assert!(contents.contains("Task revision packet: 1"));
    assert!(contents.contains("Ready to accept: no"));
    assert!(contents.contains("- failed: check"));
    assert!(contents.contains("reason:"));
}

// @verifies LIFECYCLE.TASK_CHECK.RENDERS_CHECK_PACKETS_FOR_REVIEW_ITEMS
#[test]
fn task_check_renders_packets_for_review_items() {
    let repo_root = unique_temp_dir("task-check-packet");
    init_started_task(&repo_root, "1");
    install_review_item(&repo_root);

    let output = run_err(&repo_root, &["task", "check", "1"]);
    assert!(output.contains("Task check result: 1"));
    assert!(output.contains("Check packets:"));
    assert!(output.contains("Task check packet: 1"));
    assert!(output.contains("Review: review"));
}

// @verifies LIFECYCLE.TASK_CHECK.ORDINARY_PATH_LEAVES_PRIVILEGED_APPROVAL_PENDING
#[test]
fn task_check_leaves_privileged_approval_pending_without_secret() {
    let repo_root = unique_temp_dir("task-check-pending");
    init_started_task(&repo_root, "1");
    install_review_item(&repo_root);

    let output = run_err(&repo_root, &["task", "check", "1"]);
    assert!(output.contains("Ready to accept: no"));
    assert!(output.contains("Pending privileged approval:"));
    assert!(output.contains("- review"));
    assert!(!audit_artifact_path(&repo_root, "1", "review").exists());
    assert_eq!(task_status(&repo_root, "1"), "active");
}

// @verifies LIFECYCLE.TASK_CHECK.PRIVILEGED_PATH_ATTESTS_REVIEW_ITEMS
#[test]
fn task_check_from_privileged_path_attests_review_items() {
    let repo_root = unique_temp_dir("task-check-privileged-attest");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let approval_env = signoff_env(&repo_root);
    install_review_item(&repo_root);

    let output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["task", "check", "1"],
        &approval_env,
    ));
    assert!(output.contains("Task check result: 1"));
    assert!(output.contains("Ready to accept: yes"));
    assert!(output.contains("Attested reviews:"));
    assert!(output.contains("- review"));
    assert!(audit_artifact_path(&repo_root, "1", "review").exists());

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "passed"
    );
    assert!(!task["check"]["digest"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert!(!task["check"]["checked_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
}

// @verifies LIFECYCLE.TASK_CHECK.PRIVILEGED_PATH_ATTESTS_REVIEW_ITEMS
#[test]
fn task_check_from_privileged_path_attests_review_items_without_context_refs() {
    let repo_root = unique_temp_dir("task-check-privileged-attest-no-refs");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let approval_env = signoff_env(&repo_root);
    install_review_item_without_context_refs(&repo_root);

    let output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["task", "check", "1"],
        &approval_env,
    ));
    assert!(output.contains("Task check result: 1"));
    assert!(output.contains("Ready to accept: yes"));
    assert!(output.contains("Attested reviews:"));
    assert!(output.contains("- review"));
    assert!(audit_artifact_path(&repo_root, "1", "review").exists());

    let artifact = read_audit_artifact(&repo_root, "1", "review");
    assert!(artifact["reviewed_refs"]
        .as_array()
        .expect("reviewed_refs should be an array")
        .is_empty());
}

// @verifies LIFECYCLE.TASK_CHECK.PRIVILEGED_PATH_BINDS_REVIEW_ITEMS_TO_CURRENT_VCS_TARGET
#[test]
fn task_check_from_privileged_path_binds_review_items_to_current_vcs_target() {
    let repo_root = unique_temp_dir("task-check-vcs-target");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let approval_env = signoff_env(&repo_root);
    install_review_item(&repo_root);
    let workspace_root = managed_workspace_path(&repo_root, "1");
    create_empty_git_commit(&workspace_root, "review target");
    let stale_change_id = task_change_id(&repo_root, "1");
    move_to_new_jj_change(&workspace_root, "review target moved");
    let live_workspace_change_id = current_jj_change_id_in(&workspace_root);
    assert_ne!(live_workspace_change_id, stale_change_id);

    run_ok_with_owned_env(&repo_root, &["task", "check", "1"], &approval_env);

    let artifact = read_audit_artifact(&repo_root, "1", "review");
    assert_eq!(
        artifact["target"]["jj_change_id"]
            .as_str()
            .unwrap_or_default(),
        live_workspace_change_id
    );
    let expected_git_commit = current_git_commit(&workspace_root);
    assert!(
        !expected_git_commit.is_empty(),
        "expected git commit fixture for {}",
        workspace_root.display()
    );
    assert_eq!(
        artifact["target"]["git_commit"]
            .as_str()
            .unwrap_or_default(),
        expected_git_commit
    );
}

// @verifies LIFECYCLE.TASK_CHECK.RECORDS_CURRENT_TASK_STATE_DIGEST
#[test]
fn task_check_records_the_current_task_state_digest() {
    let repo_root = unique_temp_dir("task-check-digest");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("prog".to_string())),
                ("type".to_string(), TomlValue::String("check".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("check contract".to_string()),
                ),
                (
                    "command".to_string(),
                    TomlValue::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    run_ok(&repo_root, &["task", "check", "1"]);
    let first = task_file(&repo_root, "1");
    let first_digest = first["check"]["digest"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(!first_digest.is_empty());
    assert!(!first["check"]["checked_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());

    let mut rewritten = first.clone();
    rewritten["jj"]["change_id"] = TomlValue::String("changed-after-check".to_string());
    write_task_file(&repo_root, "1", &rewritten);

    run_ok(&repo_root, &["task", "check", "1"]);
    let second = task_file(&repo_root, "1");
    let second_digest = second["check"]["digest"].as_str().unwrap_or_default();
    assert!(!second["check"]["checked_at"]
        .as_str()
        .unwrap_or_default()
        .is_empty());
    assert_ne!(first_digest, second_digest);
}

// @verifies APPROVAL.SECRET.LIVES_IN_USER_LOCAL_XDG_STATE
#[test]
fn approval_secret_lives_in_user_local_xdg_state() {
    let repo_root = unique_temp_dir("approval-secret-xdg");
    init_started_task(&repo_root, "1");
    install_review_item(&repo_root);
    write_secret(&repo_root, "signoff-secret\n");
    let approval_env = signoff_env(&repo_root);

    run_ok_with_owned_env(&repo_root, &["task", "check", "1"], &approval_env);

    let path = signoff_secret_path(&repo_root);
    assert!(path.exists());
    assert!(path.starts_with(signoff_state_home(&repo_root).join("kimura")));
    assert!(!path.starts_with(repo_root.join(".kimura")));
}

// @verifies APPROVAL.SECRET.EMPTY_OVERRIDE_FAILS_CLOSED
#[test]
fn empty_approval_secret_override_fails_closed() {
    let repo_root = unique_temp_dir("approval-secret-empty-override");
    init_started_task(&repo_root, "1");
    install_review_item(&repo_root);
    write_secret(&repo_root, "signoff-secret\n");
    let mut approval_env = signoff_env(&repo_root);
    approval_env.push((
        "KIMURA_REVIEW_SIGNING_SECRET_PATH".to_string(),
        String::new(),
    ));

    let output = run_err_with_owned_env(&repo_root, &["task", "check", "1"], &approval_env);
    assert!(output.contains("empty KIMURA_REVIEW_SIGNING_SECRET_PATH"));
    assert!(!audit_artifact_path(&repo_root, "1", "review").exists());
}

// @verifies APPROVAL.SECRET.EMPTY_SECRET_FILE_FAILS_CLOSED
#[test]
fn empty_approval_secret_file_fails_closed() {
    let repo_root = unique_temp_dir("approval-secret-empty-file");
    init_started_task(&repo_root, "1");
    install_review_item(&repo_root);
    let secret_path = signoff_state_home(&repo_root)
        .join("kimura")
        .join("signoff-secret");
    std::fs::create_dir_all(secret_path.parent().expect("signoff-secret parent"))
        .expect("create signoff-secret parent");
    std::fs::write(&secret_path, "").expect("write empty signoff secret");
    let approval_env = signoff_env(&repo_root);

    let output = run_err_with_owned_env(&repo_root, &["task", "check", "1"], &approval_env);
    assert!(output.contains("empty review signing secret"));
    assert!(!audit_artifact_path(&repo_root, "1", "review").exists());
}

// @verifies APPROVAL.REQUIRES_PRIVILEGED_APPROVAL_PATH
#[test]
fn task_check_attestation_requires_a_privileged_execution_path() {
    let repo_root = unique_temp_dir("task-check-privileged-path");
    init_started_task(&repo_root, "1");
    install_review_item(&repo_root);

    let ordinary = run_err(&repo_root, &["task", "check", "1"]);
    assert!(ordinary.contains("Pending privileged approval:"));
    assert!(!audit_artifact_path(&repo_root, "1", "review").exists());

    write_secret(&repo_root, "signoff-secret\n");
    let approval_env = signoff_env(&repo_root);
    let privileged = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["task", "check", "1"],
        &approval_env,
    ));
    assert!(privileged.contains("Attested reviews:"));
    assert!(audit_artifact_path(&repo_root, "1", "review").exists());
}

// @verifies LIFECYCLE.TASK_ACCEPT.REQUIRES_PRIVILEGED_APPROVAL_FOR_REVIEW_ITEMS
#[test]
fn task_accept_requires_privileged_approval_for_review_items() {
    let repo_root = unique_temp_dir("accept-requires-approval");
    init_started_task(&repo_root, "1");
    install_review_item(&repo_root);

    run_err(&repo_root, &["task", "check", "1"]);
    write_secret(&repo_root, "signoff-secret\n");
    let approval_env = signoff_env(&repo_root);

    let output = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &approval_env);
    assert!(output.contains("Accepted: no"));
    assert!(output.contains("Missing privileged approvals:"));
    assert!(output.contains("- review"));
}

// @verifies LIFECYCLE.TASK_ACCEPT.REQUIRES_CURRENT_TASK_CHECK
#[test]
fn task_accept_requires_current_task_check() {
    let repo_root = unique_temp_dir("accept-requires-check");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("prog".to_string())),
                ("type".to_string(), TomlValue::String("check".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("check contract".to_string()),
                ),
                (
                    "command".to_string(),
                    TomlValue::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_err(&repo_root, &["task", "accept", "1"]);
    assert!(output.contains("Accepted: no"));
    assert!(output.contains("Task check required: rerun `kimura task check` before accepting."));
    assert_ne!(task_status(&repo_root, "1"), "accepted");
}

// @verifies LIFECYCLE.TASK_ACCEPT.REJECTS_TAMPERED_PRIVILEGED_APPROVAL
#[test]
fn task_accept_rejects_tampered_privileged_approval() {
    let repo_root = unique_temp_dir("accept-tampered-approval");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let approval_env = signoff_env(&repo_root);
    set_task_acceptance(
        &repo_root,
        "1",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("review".to_string())),
                ("type".to_string(), TomlValue::String("review".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    TomlValue::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    run_ok_with_owned_env(&repo_root, &["task", "check", "1"], &approval_env);

    let path = audit_artifact_path(&repo_root, "1", "review");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read artifact {}: {err}", path.display()));
    let mut artifact: serde_json::Value =
        serde_json::from_str(&raw).expect("artifact should parse as json");
    artifact["signature"]["value"] = serde_json::Value::String("tampered".to_string());
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&artifact).expect("artifact should serialize"),
    )
    .unwrap_or_else(|err| panic!("failed to rewrite artifact {}: {err}", path.display()));

    let output = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &approval_env);
    assert!(output.contains("Accepted: no"));
    assert!(output.contains("Missing privileged approvals:"));
    assert!(output.contains("- review"));
}

// @verifies LIFECYCLE.TASK_ACCEPT.REJECTS_STALE_TASK_CHECK_AFTER_TASK_STATE_CHANGE
#[test]
fn task_accept_rejects_stale_task_check_after_task_state_changes() {
    let repo_root = unique_temp_dir("accept-stale-check");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let approval_env = signoff_env(&repo_root);
    set_task_acceptance(
        &repo_root,
        "1",
        vec![TomlValue::Table(
            [
                ("id".to_string(), TomlValue::String("prog".to_string())),
                ("type".to_string(), TomlValue::String("check".to_string())),
                (
                    "description".to_string(),
                    TomlValue::String("check contract".to_string()),
                ),
                (
                    "command".to_string(),
                    TomlValue::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    run_ok_with_owned_env(&repo_root, &["task", "check", "1"], &approval_env);
    let mut task = task_file(&repo_root, "1");
    task["jj"]["change_id"] = TomlValue::String("changed-after-check".to_string());
    write_task_file(&repo_root, "1", &task);

    let output = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &approval_env);
    assert!(output.contains("Accepted: no"));
    assert!(
        output.contains("Checked task state is stale: rerun `kimura task check` before accepting.")
    );
}
