use std::process::Command;

use chrono::Utc;

use crate::audit::{build_review_packet, verify_review_signoff};
use crate::error::{CommandError, Result};
use crate::model::{
    AcceptResult, AcceptanceStatus, CheckResult, KimuraConfig, TaskFile, TaskStatus,
};
use crate::shell::program_shell;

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

pub fn check_task(task: &mut TaskFile) -> Result<CheckResult> {
    let mut passed_checks = Vec::new();
    let mut failed_checks = Vec::new();

    for item in &mut task.acceptance {
        if !item.is_check() {
            continue;
        }
        if item.command.is_empty() {
            item.status = AcceptanceStatus::Failed;
            failed_checks.push(item.id.clone());
            continue;
        }
        match run_check(&item.command) {
            Ok(()) => {
                item.status = AcceptanceStatus::Passed;
                passed_checks.push(item.id.clone());
            }
            Err(_) => {
                item.status = AcceptanceStatus::Failed;
                failed_checks.push(item.id.clone());
            }
        }
    }

    Ok(CheckResult {
        task_id: task.id.clone(),
        passed_checks,
        failed_checks,
    })
}

pub fn accept_task(
    repo_root: &std::path::Path,
    config: &KimuraConfig,
    task: &mut TaskFile,
    note: String,
) -> Result<AcceptResult> {
    let check_result = check_task(task)?;
    let mut pending_reviews = Vec::new();
    let mut review_packets = Vec::new();
    let task_snapshot = task.clone();

    for item in &mut task.acceptance {
        if !item.is_review() {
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
            pending_reviews.push(item.id.clone());
            review_packets.push(build_review_packet(repo_root, &task_snapshot, item)?);
        }
    }

    let accepted = check_result.failed_checks.is_empty() && pending_reviews.is_empty();
    if accepted {
        task.status = TaskStatus::Accepted;
        task.closeout.accepted_at = Utc::now().to_rfc3339();
        task.closeout.notes = note.clone();
    } else {
        task.closeout.notes = note.clone();
    }

    Ok(AcceptResult {
        task_id: task.id.clone(),
        accepted,
        note,
        passed_checks: check_result.passed_checks,
        failed_checks: check_result.failed_checks,
        pending_reviews,
        review_packets,
    })
}
