use std::process::Command;

use chrono::Utc;

use crate::audit::verify_pass_artifact;
use crate::error::{CommandError, Result};
use crate::model::{CloseResult, TaskFile, TjjConfig};
use crate::shell::program_shell;

fn run_programmatic_check(command: &str) -> Result<()> {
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

pub fn close_task(
    repo_root: &std::path::Path,
    config: &TjjConfig,
    task: &mut TaskFile,
    note: String,
) -> Result<CloseResult> {
    let mut passed_programmatic = Vec::new();
    let mut failed_programmatic = Vec::new();
    let mut pending_audited = Vec::new();
    let task_snapshot = task.clone();

    for item in &mut task.acceptance {
        match item.item_type.as_str() {
            "programmatic" => {
                if item.command.is_empty() {
                    item.status = "failed".to_string();
                    failed_programmatic.push(item.id.clone());
                    continue;
                }
                match run_programmatic_check(&item.command) {
                    Ok(()) => {
                        item.status = "passed".to_string();
                        passed_programmatic.push(item.id.clone());
                    }
                    Err(_) => {
                        item.status = "failed".to_string();
                        failed_programmatic.push(item.id.clone());
                    }
                }
            }
            "audited" => {
                let verified = verify_pass_artifact(
                    repo_root,
                    config,
                    &task_snapshot,
                    &item.id,
                    &item.auditor_profile,
                )?;
                if verified {
                    item.status = "passed".to_string();
                } else {
                    item.status = "pending".to_string();
                    pending_audited.push(item.id.clone());
                }
            }
            _ => {}
        }
    }

    let closed = failed_programmatic.is_empty() && pending_audited.is_empty();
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
        passed_programmatic,
        failed_programmatic,
        pending_audited,
    })
}
