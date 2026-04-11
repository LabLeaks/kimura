use std::process::Command;

use chrono::Utc;

use crate::audit::{build_review_packet, verify_review_signoff};
use crate::error::{CommandError, Result};
use crate::model::{CheckResult, CloseResult, TaskFile, TjjConfig};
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
            item.status = "failed".to_string();
            failed_checks.push(item.id.clone());
            continue;
        }
        match run_check(&item.command) {
            Ok(()) => {
                item.status = "passed".to_string();
                passed_checks.push(item.id.clone());
            }
            Err(_) => {
                item.status = "failed".to_string();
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

pub fn close_task(
    repo_root: &std::path::Path,
    config: &TjjConfig,
    task: &mut TaskFile,
    note: String,
) -> Result<CloseResult> {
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
            item.status = "passed".to_string();
        } else {
            item.status = "pending".to_string();
            pending_reviews.push(item.id.clone());
            review_packets.push(build_review_packet(repo_root, &task_snapshot, item)?);
        }
    }

    let closed = check_result.failed_checks.is_empty() && pending_reviews.is_empty();
    if closed {
        task.status = "closed".to_string();
        task.closeout.closed_at = Utc::now().to_rfc3339();
        task.closeout.notes = note.clone();
    } else {
        task.closeout.notes = note.clone();
    }

    Ok(CloseResult {
        task_id: task.id.clone(),
        closed,
        note,
        passed_checks: check_result.passed_checks,
        failed_checks: check_result.failed_checks,
        pending_reviews,
        review_packets,
    })
}
