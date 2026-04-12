mod common;

use common::*;

// @verifies LIFECYCLE.TASK_REVIEW.RENDERS_PACKET_WITHOUT_SIGNING
#[test]
fn task_review_renders_packet_without_signing() {
    let repo_root = unique_temp_dir("task-review");
    init_started_task(&repo_root, "1");
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["review the current task state"],
        vec!["capture a clean packet"],
    );
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_ok(&repo_root, &["task", "review", "1", "review"]);
    assert!(output.contains("Task review packet: 1"));
    assert!(output.contains("Review: review"));
    assert!(output.contains("Reviewed refs:"));
    assert!(output.contains("- README.md"));
    assert!(!audit_artifact_path(&repo_root, "1", "review").exists());
    assert_eq!(task_status(&repo_root, "1"), "planned");
}

// @verifies LIFECYCLE.TASK_REVIEW.REJECTS_NON_REVIEW_ITEMS
#[test]
fn task_review_rejects_non_review_items() {
    let repo_root = unique_temp_dir("task-review-non-review");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("not a review".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_err(&repo_root, &["task", "review", "1", "check"]);
    assert!(output.contains("item is not a review: check"));
}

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
        Value::String("tampered task contract".to_string()),
    );
    let path = repo_root.join(".kimura").join("tasks").join("1.toml");
    std::fs::write(&path, task.to_string())
        .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", path.display()));

    let output = run_err(&repo_root, &["task", "show", "1"]);
    assert!(output.contains("task contract mutated after creation: 1"));
}

// @verifies LIFECYCLE.TASK_ACCEPT.REQUIRES_SIGNED_REVIEWS
#[test]
fn task_accept_stays_pending_until_required_review_is_signed() {
    let repo_root = unique_temp_dir("accept-review");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["compare against README contract"],
        vec!["update implementation", "re-run audit"],
    );
    set_task_acceptance(
        &repo_root,
        "1",
        vec![
            Value::Table(
                [
                    ("id".to_string(), Value::String("prog".to_string())),
                    ("type".to_string(), Value::String("check".to_string())),
                    (
                        "description".to_string(),
                        Value::String("check contract".to_string()),
                    ),
                    (
                        "command".to_string(),
                        Value::String("printf ok".to_string()),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
            Value::Table(
                [
                    ("id".to_string(), Value::String("review".to_string())),
                    ("type".to_string(), Value::String("review".to_string())),
                    (
                        "description".to_string(),
                        Value::String("manual review".to_string()),
                    ),
                    (
                        "reviewer_profile".to_string(),
                        Value::String("spark-reviewer".to_string()),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
        ],
    );

    let blocked = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &signoff_env);
    assert!(blocked.contains("Accepted: no"));
    assert!(blocked.contains("- passed: prog"));
    assert!(blocked.contains("Missing reviews:"));
    assert!(blocked.contains("- review"));
    assert!(blocked.contains("Task review packet: 1"));

    let task = task_file(&repo_root, "1");
    assert_ne!(task_status(&repo_root, "1"), "accepted");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "passed"
    );
    assert_eq!(
        task["acceptance"][1]["status"].as_str().unwrap_or_default(),
        "pending"
    );

    let signoff_output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "looks good",
            "--verdict",
            "pass",
        ],
        &signoff_env,
    ));
    assert!(signoff_output.contains("Task signoff result: 1"));
    assert!(signoff_output.contains("Task: 1 spec task"));
    assert!(signoff_output.contains("Task status: planned"));
    assert!(signoff_output.contains("Review: review"));
    assert!(signoff_output.contains("Review description: manual review"));
    assert!(signoff_output.contains("JJ change:"));
    assert!(signoff_output.contains("Reviewed refs:"));
    assert!(signoff_output.contains("- README.md"));
    assert!(signoff_output.contains("Context guidance:"));
    assert!(signoff_output.contains("- compare against README contract"));
    assert!(signoff_output.contains("Planned work:"));
    assert!(signoff_output.contains("- update implementation"));
    assert!(signoff_output.contains("Reviewer summary:"));
    assert!(signoff_output.contains("- looks good"));
    assert!(audit_artifact_path(&repo_root, "1", "review").exists());

    let accepted = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["task", "accept", "1", "--note", "accepted"],
        &signoff_env,
    ));
    assert!(accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "1"), "accepted");

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["acceptance"][1]["status"].as_str().unwrap_or_default(),
        "passed"
    );
    assert_eq!(
        task["closeout"]["notes"].as_str().unwrap_or_default(),
        "accepted"
    );
}

// @verifies LIFECYCLE.TASK_ACCEPT.REJECTS_TAMPERED_REVIEW_SIGNOFF
#[test]
fn task_accept_rejects_tampered_review_signoff() {
    let repo_root = unique_temp_dir("accept-tampered-signoff");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "looks good",
            "--verdict",
            "pass",
        ],
        &signoff_env,
    );
    let mut artifact = read_audit_artifact(&repo_root, "1", "review");
    artifact["summary"] = JsonValue::String("tampered".to_string());
    write_audit_artifact(&repo_root, "1", "review", &artifact);

    let blocked = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &signoff_env);
    assert!(blocked.contains("Accepted: no"));
    assert!(blocked.contains("Missing reviews:"));
    assert!(blocked.contains("- review"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "pending"
    );
}

// @verifies LIFECYCLE.TASK_ACCEPT.REJECTS_STALE_SIGNOFF_AFTER_TASK_STATE_CHANGE
#[test]
fn task_accept_rejects_stale_pass_signoff_after_task_state_changes() {
    let repo_root = unique_temp_dir("accept-stale-signoff");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "looks good",
            "--verdict",
            "pass",
        ],
        &signoff_env,
    );

    let reviewed_change_id = task_change_id(&repo_root, "1");
    run_jj_ok(&repo_root, &["describe", "-m", "post-audit change"]);
    run_jj_ok(&repo_root, &["new"]);

    let changed_change_id = current_jj_change_id(&repo_root);
    assert_ne!(reviewed_change_id, changed_change_id);

    let mut task = task_file(&repo_root, "1");
    let jj = ensure_table(&mut task, "jj");
    jj.insert("change_id".to_string(), Value::String(changed_change_id));
    write_task_file(&repo_root, "1", &task);

    let blocked = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &signoff_env);
    assert!(blocked.contains("Accepted: no"));
    assert!(blocked.contains("Missing reviews:"));
    assert!(blocked.contains("- review"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");
}

// @verifies LIFECYCLE.TASK_ACCEPT.REJECTS_SIGNOFF_AFTER_REVIEW_CONTRACT_DRIFT
#[test]
fn task_accept_rejects_pass_signoff_after_review_contract_drift() {
    let repo_root = unique_temp_dir("accept-review-contract-drift");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "looks good",
            "--verdict",
            "pass",
        ],
        &signoff_env,
    );

    let mut task = task_file(&repo_root, "1");
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "description".to_string(),
        Value::String("materially changed task contract".to_string()),
    );
    write_task_file(&repo_root, "1", &task);

    let blocked = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &signoff_env);
    assert!(blocked.contains("Accepted: no"));
    assert!(blocked.contains("Missing reviews:"));
    assert!(blocked.contains("- review"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");
}

// @verifies LIFECYCLE.TASK_SIGNOFF.FAIL_VERDICTS_WRITE_SEPARATE_FEEDBACK
#[test]
fn task_signoff_fail_writes_separate_feedback_archive() {
    let repo_root = unique_temp_dir("signoff-fail-feedback");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["capture failure reasons cleanly"],
        vec!["add regression coverage"],
    );
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "missing regression test coverage",
            "--verdict",
            "fail",
        ],
        &signoff_env,
    ));
    assert!(output.contains("Verdict: fail"));
    assert!(output.contains("Reviewer summary:"));
    assert!(output.contains("- missing regression test coverage"));
    assert!(!audit_artifact_path(&repo_root, "1", "review").exists());

    let failure_dir = audit_failure_dir(&repo_root, "1", "review");
    let entries = std::fs::read_dir(&failure_dir)
        .unwrap_or_else(|err| {
            panic!(
                "failed to read failure dir {}: {err}",
                failure_dir.display()
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 1);
}

// @verifies LIFECYCLE.TASK_SIGNOFF.REJECTS_NON_REVIEW_ITEMS
#[test]
fn task_signoff_rejects_non_review_items() {
    let repo_root = unique_temp_dir("signoff-non-review");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("not a review".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_err_with_owned_env(
        &repo_root,
        &["task", "signoff", "1", "check", "--summary", "nope"],
        &signoff_env,
    );
    assert!(output.contains("item is not a review: check"));
}
