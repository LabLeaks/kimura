/**
@module KIMURA.RUNTIME.ACCEPTANCE
Separates readiness attestation from closure by checking exact current task state, recording privileged approval artifacts, and deciding acceptability without becoming a general task lifecycle owner.
*/
// @fileimplements KIMURA.RUNTIME.ACCEPTANCE
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::Utc;
use sha2::{Digest, Sha256};

use crate::error::{CommandError, Result};
use crate::local::inspect_local_state;
use crate::model::{
    AcceptResult, AcceptanceStatus, CheckResult, FailedCheck, KimuraConfig, ReviewVerdict,
    TaskFile, TaskStatus,
};
use crate::review_artifact::{create_signoff_artifact, verify_review_signoff};
use crate::review_packet::build_review_packet;
use crate::review_signing::signing_secret_available;
use crate::shell::program_shell;
use crate::task_graph::ensure_no_live_descendants;
use crate::task_store::{parse_task_file, resolve_task_path, write_task_file};
use crate::workspace_discovery::workspace_root_for;

fn run_check(command: &str, cwd: &Path) -> Result<()> {
    let shell = program_shell();
    let status = Command::new(&shell)
        .current_dir(cwd)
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

fn check_command_cwd(repo_root: &Path, task: &TaskFile) -> Result<PathBuf> {
    if task.jj.workspace.trim().is_empty() {
        Ok(repo_root.to_path_buf())
    } else {
        workspace_root_for(repo_root, &task.jj.workspace)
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

fn work_context_dir(repo_root: &Path, task_id: &str) -> PathBuf {
    repo_root.join(".kimura").join("work").join(task_id)
}

fn revision_packet_path(repo_root: &Path, task_id: &str) -> PathBuf {
    work_context_dir(repo_root, task_id).join("revision-packet.txt")
}

fn render_revision_packet(task: &TaskFile, result: &CheckResult) -> String {
    let mut lines = vec![
        format!("Task revision packet: {}", task.id),
        format!("Task: {} {}", task.id, task.title),
        format!("Task status: {}", task.status),
        format!(
            "Ready to accept: {}",
            if result.ready_to_accept { "yes" } else { "no" }
        ),
        format!("Checked at: {}", task.check.checked_at),
        format!("Check digest: {}", task.check.digest),
        "Checks:".to_string(),
    ];

    if result.passed_checks.is_empty() && result.failed_checks.is_empty() {
        lines.push("- none".to_string());
    } else {
        for id in &result.passed_checks {
            lines.push(format!("- passed: {id}"));
        }
        for id in &result.failed_checks {
            lines.push(format!("- failed: {id}"));
            if let Some(detail) = result
                .failed_check_details
                .iter()
                .find(|detail| detail.id == *id && !detail.reason.is_empty())
            {
                lines.push(format!("  reason: {}", detail.reason));
            }
        }
    }

    if !result.attested_reviews.is_empty() {
        lines.push("Attested reviews:".to_string());
        for id in &result.attested_reviews {
            lines.push(format!("- {id}"));
        }
    }

    if !result.pending_reviews.is_empty() {
        lines.push("Pending privileged approval:".to_string());
        for id in &result.pending_reviews {
            lines.push(format!("- {id}"));
        }
    }

    if !result.check_packets.is_empty() {
        lines.push("Check packets:".to_string());
        for packet in &result.check_packets {
            lines.push(String::new());
            lines.push(crate::render::render_review_packet(packet));
        }
    }

    lines.join("\n")
}

fn persist_revision_packet(
    repo_root: &Path,
    task: &TaskFile,
    result: &CheckResult,
) -> Result<Option<String>> {
    let packet_path = revision_packet_path(repo_root, &task.id);
    if result.ready_to_accept {
        if packet_path.exists() {
            std::fs::remove_file(&packet_path).map_err(|source| crate::error::KimuraError::Io {
                context: format!("removing {}", packet_path.display()),
                source,
            })?;
        }
        return Ok(None);
    }

    let context_dir = work_context_dir(repo_root, &task.id);
    std::fs::create_dir_all(&context_dir).map_err(|source| crate::error::KimuraError::Io {
        context: format!("creating {}", context_dir.display()),
        source,
    })?;
    std::fs::write(&packet_path, render_revision_packet(task, result)).map_err(|source| {
        crate::error::KimuraError::Io {
            context: format!("writing {}", packet_path.display()),
            source,
        }
    })?;

    Ok(Some(packet_path.display().to_string()))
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReviewAttestationPolicy {
    AllowPrivilegedApproval,
    LeavePending,
}

fn run_acceptance_checks(repo_root: &Path, task: &mut TaskFile) -> Result<CheckPassState> {
    let mut state = CheckPassState::default();
    let cwd = check_command_cwd(repo_root, task)?;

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
        match run_check(&item.command, &cwd) {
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

    Ok(state)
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
        let packet = build_review_packet(repo_root, &task_snapshot, &review)?;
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

fn check_task_with_review_attestation_policy(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task: &mut TaskFile,
    review_attestation_policy: ReviewAttestationPolicy,
) -> Result<CheckResult> {
    let checks = run_acceptance_checks(repo_root, task)?;
    let privileged_approval_available = match review_attestation_policy {
        ReviewAttestationPolicy::AllowPrivilegedApproval => signing_secret_available()?,
        ReviewAttestationPolicy::LeavePending => false,
    };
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
        revision_packet_path: None,
    })
}

pub fn check_task(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task: &mut TaskFile,
) -> Result<CheckResult> {
    check_task_with_review_attestation_policy(
        repo_root,
        config,
        task,
        ReviewAttestationPolicy::AllowPrivilegedApproval,
    )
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
    let mut result = check_task(repo_root, config, &mut task)?;
    write_task_file(&task)?;
    result.revision_packet_path = persist_revision_packet(repo_root, &task, &result)?;
    Ok(result)
}

pub fn check_existing_task_without_privileged_review_attestation(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task_id: &str,
) -> Result<CheckResult> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let mut result = check_task_with_review_attestation_policy(
        repo_root,
        config,
        &mut task,
        ReviewAttestationPolicy::LeavePending,
    )?;
    write_task_file(&task)?;
    result.revision_packet_path = persist_revision_packet(repo_root, &task, &result)?;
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
