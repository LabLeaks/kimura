// @fileimplements KIMURA.TESTS.ACCEPTANCE
mod common;

use common::*;
use toml::Value as TomlValue;

// @verifies REVIEW.IMMUTABLE_TASK_CONTRACT_MUTATION_IS_REJECTED
#[test]
fn task_contract_mutation_without_replacement_is_rejected() {
    let repo_root = unique_temp_dir("task-contract-mutation");
    init_started_task(&repo_root, "1");

    let mut task = task_file(&repo_root, "1");
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "description".to_string(),
        TomlValue::String("tampered task contract".to_string()),
    );
    let path = repo_root.join(".kimura").join("tasks").join("1.toml");
    std::fs::write(&path, task.to_string())
        .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", path.display()));

    let output = run_err(&repo_root, &["task", "show", "1"]);
    assert!(output.contains("task contract mutated after creation: 1"));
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
    assert_eq!(task_status(&repo_root, "1"), "planned");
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
    let path = repo_root.join(".kimura").join("tasks").join("1.toml");
    std::fs::write(&path, rewritten.to_string())
        .unwrap_or_else(|err| panic!("failed to rewrite task file {}: {err}", path.display()));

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
    let path = repo_root.join(".kimura").join("tasks").join("1.toml");
    std::fs::write(&path, task.to_string())
        .unwrap_or_else(|err| panic!("failed to rewrite task file {}: {err}", path.display()));

    let output = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &approval_env);
    assert!(output.contains("Accepted: no"));
    assert!(
        output.contains("Checked task state is stale: rerun `kimura task check` before accepting.")
    );
}
