/**
@module KIMURA.RUNTIME.ACCEPTANCE
Separates readiness attestation from closure by checking exact current task state, recording privileged approval artifacts, and deciding acceptability without becoming a general task lifecycle owner.
*/
// @fileimplements KIMURA.RUNTIME.ACCEPTANCE
use std::process::Command;

use chrono::Utc;
use sha2::{Digest, Sha256};

use crate::error::{CommandError, Result};
use crate::local::inspect_local_state;
use crate::model::{
    AcceptResult, AcceptanceStatus, CheckResult, FailedCheck, KimuraConfig, ReviewVerdict,
    TaskFile, TaskStatus,
};
use crate::review_artifact::{
    build_review_packet, create_signoff_artifact, signing_secret_available, verify_review_signoff,
};
use crate::shell::program_shell;
use crate::task_graph::ensure_no_live_descendants;
use crate::task_store::{parse_task_file, resolve_task_path, write_task_file};

fn run_check(command: &str) -> Result<()> {
    let shell = program_shell();
    let status = Command::new(&shell)
        .args(["-lc", command])
        .status()
        .map_err(|source| CommandError::Spawn {
            program: format!("{shell} -lc {command}"),
            source,
        })?;

    if status.success() {
        Ok(())
    } else {
        Err(CommandError::Failed {
            program: format!("{shell} -lc {command}"),
            stderr: format!(" (exit {status})"),
        }
        .into())
    }
}

fn current_task_check_digest(task: &TaskFile) -> Result<String> {
    let payload = serde_json::to_vec(&serde_json::json!({
        "task_id": task.id,
        "contract_digest": task.contract_digest,
        "jj_change_id": task.jj.change_id,
        "acceptance_state": task.acceptance.iter().map(|item| serde_json::json!({
            "id": item.id,
            "type": item.item_type.as_str(),
            "status": item.status.as_str(),
        })).collect::<Vec<_>>(),
    }))
    .map_err(|source| crate::error::KimuraError::JsonSerialize {
        context: format!("task check digest {}", task.id),
        source,
    })?;
    Ok(hex::encode(Sha256::digest(payload)))
}

#[derive(Debug, Default)]
struct CheckPassState {
    passed_checks: Vec<String>,
    failed_checks: Vec<String>,
    failed_check_details: Vec<FailedCheck>,
}

#[derive(Debug, Default)]
struct ReviewCheckState {
    attested_reviews: Vec<String>,
    pending_reviews: Vec<String>,
    check_packets: Vec<crate::model::ReviewPacket>,
}

#[derive(Debug, Default)]
struct AcceptabilityState {
    passed_checks: Vec<String>,
    failed_checks: Vec<String>,
    pending_reviews: Vec<String>,
}

fn run_acceptance_checks(task: &mut TaskFile) -> CheckPassState {
    let mut state = CheckPassState::default();

    for item in &mut task.acceptance {
        if !item.is_check() {
            continue;
        }
        if item.command.trim().is_empty() {
            item.status = AcceptanceStatus::Failed;
            state.failed_checks.push(item.id.clone());
            state.failed_check_details.push(FailedCheck {
                id: item.id.clone(),
                reason: "missing check command".to_string(),
            });
            continue;
        }
        match run_check(&item.command) {
            Ok(()) => {
                item.status = AcceptanceStatus::Passed;
                state.passed_checks.push(item.id.clone());
            }
            Err(error) => {
                item.status = AcceptanceStatus::Failed;
                state.failed_checks.push(item.id.clone());
                state.failed_check_details.push(FailedCheck {
                    id: item.id.clone(),
                    reason: error.to_string(),
                });
            }
        }
    }

    state
}

fn attest_review_items(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task: &mut TaskFile,
    checks_failed: bool,
    privileged_approval_available: bool,
) -> Result<ReviewCheckState> {
    let mut state = ReviewCheckState::default();
    let task_snapshot = task.clone();
    let mut reviews_to_attest = Vec::new();

    for index in 0..task.acceptance.len() {
        if !task.acceptance[index].is_review() {
            continue;
        }
        let review = task.acceptance[index].clone();
        let packet = build_review_packet(&task_snapshot, &review)?;
        state.check_packets.push(packet);

        if checks_failed || !privileged_approval_available {
            task.acceptance[index].status = AcceptanceStatus::Pending;
            state.pending_reviews.push(review.id.clone());
            continue;
        }

        reviews_to_attest.push((index, review));
    }

    for (_, review) in &reviews_to_attest {
        create_signoff_artifact(
            repo_root,
            config,
            &task_snapshot,
            review,
            ReviewVerdict::Pass,
            "task check attested current state",
            None,
        )?;
    }

    for (index, review) in reviews_to_attest {
        task.acceptance[index].status = AcceptanceStatus::Passed;
        state.attested_reviews.push(review.id);
    }

    Ok(state)
}

fn accept_without_contract(task: &mut TaskFile, note: String) -> AcceptResult {
    task.status = TaskStatus::Accepted;
    task.closeout.accepted_at = Utc::now().to_rfc3339();
    task.closeout.notes = note.clone();
    AcceptResult {
        task_id: task.id.clone(),
        accepted: true,
        note,
        passed_checks: Vec::new(),
        failed_checks: Vec::new(),
        pending_reviews: Vec::new(),
        check_required: false,
        stale_check: false,
    }
}

fn ensure_acceptance_workspace_has_no_active_local_execution(
    repo_root: &std::path::Path,
    task: &TaskFile,
) -> Result<()> {
    if task.jj.workspace.trim().is_empty() {
        return Ok(());
    }

    let local_status = inspect_local_state(repo_root, &task.jj.workspace)?;
    if local_status.state.is_some() {
        return Err(
            crate::error::TaskStateError::AcceptWhileLocalExecutionActive {
                task_id: task.id.clone(),
                workspace: task.jj.workspace.clone(),
            }
            .into(),
        );
    }
    Ok(())
}

fn evaluate_acceptability(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task: &mut TaskFile,
) -> Result<AcceptabilityState> {
    let mut state = AcceptabilityState::default();
    let task_snapshot = task.clone();

    for item in &mut task.acceptance {
        if item.is_check() {
            match item.status {
                AcceptanceStatus::Passed => state.passed_checks.push(item.id.clone()),
                AcceptanceStatus::Failed | AcceptanceStatus::Pending => {
                    state.failed_checks.push(item.id.clone())
                }
            }
            continue;
        }

        let verified = verify_review_signoff(
            repo_root,
            config,
            &task_snapshot,
            &item.id,
            &item.reviewer_profile,
        )?;
        if verified {
            item.status = AcceptanceStatus::Passed;
        } else {
            item.status = AcceptanceStatus::Pending;
            state.pending_reviews.push(item.id.clone());
        }
    }

    Ok(state)
}

pub fn check_task(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task: &mut TaskFile,
) -> Result<CheckResult> {
    let checks = run_acceptance_checks(task);
    let privileged_approval_available = signing_secret_available();
    let reviews = attest_review_items(
        repo_root,
        config,
        task,
        !checks.failed_checks.is_empty(),
        privileged_approval_available,
    )?;

    task.check.digest = current_task_check_digest(task)?;
    task.check.checked_at = Utc::now().to_rfc3339();

    Ok(CheckResult {
        task_id: task.id.clone(),
        passed_checks: checks.passed_checks,
        failed_checks: checks.failed_checks,
        failed_check_details: checks.failed_check_details,
        attested_reviews: reviews.attested_reviews,
        pending_reviews: reviews.pending_reviews,
        check_packets: reviews.check_packets,
        ready_to_accept: task
            .acceptance
            .iter()
            .all(|item| item.status == AcceptanceStatus::Passed),
    })
}

pub fn accept_task(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task: &mut TaskFile,
    note: String,
) -> Result<AcceptResult> {
    ensure_acceptance_workspace_has_no_active_local_execution(repo_root, task)?;

    if task.acceptance.is_empty() {
        return Ok(accept_without_contract(task, note));
    }

    let current_digest = current_task_check_digest(task)?;
    let check_required = task.check.digest.trim().is_empty();
    let stale_check = !check_required && task.check.digest != current_digest;
    let acceptability = if !check_required && !stale_check {
        evaluate_acceptability(repo_root, config, task)?
    } else {
        AcceptabilityState::default()
    };

    let accepted = !check_required
        && !stale_check
        && acceptability.failed_checks.is_empty()
        && acceptability.pending_reviews.is_empty();
    if accepted {
        task.status = TaskStatus::Accepted;
        task.closeout.accepted_at = Utc::now().to_rfc3339();
        task.closeout.notes = note.clone();
    }

    Ok(AcceptResult {
        task_id: task.id.clone(),
        accepted,
        note,
        passed_checks: acceptability.passed_checks,
        failed_checks: acceptability.failed_checks,
        pending_reviews: acceptability.pending_reviews,
        check_required,
        stale_check,
    })
}

pub fn check_existing_task(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task_id: &str,
) -> Result<CheckResult> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let result = check_task(repo_root, config, &mut task)?;
    write_task_file(&task)?;
    Ok(result)
}

pub fn accept_existing_task(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task_id: &str,
    note: String,
) -> Result<AcceptResult> {
    ensure_no_live_descendants(repo_root, config, task_id)?;

    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let result = accept_task(repo_root, config, &mut task, note)?;
    write_task_file(&task)?;
    Ok(result)
}
