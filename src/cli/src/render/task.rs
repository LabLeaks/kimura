use crate::model::{AuditResult, CancelResult, CloseResult, TaskFile};

pub fn render_execution_brief(task: &TaskFile) -> String {
    let mut lines = vec![
        "Execution brief".to_string(),
        format!("Task: {} {}", task.id, task.title),
        format!("Status: {}", task.status),
        format!("Task file: {}", task.path.display()),
        format!("Workspace: {}", task.jj.workspace),
    ];
    if !task.parent_task.is_empty() {
        lines.push(format!("Parent task: {}", task.parent_task));
    }
    if !task.depends_on.is_empty() {
        lines.push(format!("Depends on: {}", task.depends_on.join(", ")));
    }
    if !task.jj.change_id.is_empty() {
        lines.push(format!("Change: {}", task.jj.change_id));
    }
    lines.push(String::new());
    lines.push("Description:".to_string());
    if task.description.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.push(format!("- {}", task.description));
    }
    lines.push("Planned work:".to_string());
    if task.planned_work.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.planned_work {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Context refs:".to_string());
    if task.context.refs.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.context.refs {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Context guidance:".to_string());
    if task.context.guidance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.context.guidance {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Acceptance:".to_string());
    if task.acceptance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.acceptance {
            let mut detail = String::new();
            if !item.command.is_empty() {
                detail = format!(" command={}", item.command);
            } else if !item.auditor_profile.is_empty() {
                detail = format!(" auditor={}", item.auditor_profile);
            }
            lines.push(format!(
                "- [{}] {}: {}{} status={}",
                item.item_type, item.id, item.description, detail, item.status
            ));
        }
    }
    lines.join("\n")
}

pub fn render_task_status(task: &TaskFile) -> String {
    let mut passed = 0usize;
    let mut pending = 0usize;
    let mut failed = 0usize;
    for item in &task.acceptance {
        match item.status.as_str() {
            "passed" => passed += 1,
            "failed" => failed += 1,
            _ => pending += 1,
        }
    }

    let mut lines = vec![
        format!("Task: {} {}", task.id, task.title),
        format!("Status: {}", task.status),
        format!("Task file: {}", task.path.display()),
        "JJ binding:".to_string(),
        format!(
            "- workspace: {}",
            if task.jj.workspace.is_empty() {
                "(unset)"
            } else {
                &task.jj.workspace
            }
        ),
        format!(
            "- change_id: {}",
            if task.jj.change_id.is_empty() {
                "(unset)"
            } else {
                &task.jj.change_id
            }
        ),
    ];

    if !task.parent_task.is_empty() {
        lines.push(format!("Parent task: {}", task.parent_task));
    }
    if !task.depends_on.is_empty() {
        lines.push(format!("Depends on: {}", task.depends_on.join(", ")));
    }
    lines.push(format!("Do checkpoints: {}", task.do_history.len()));
    lines.push(format!("Archived tries: {}", task.archived_tries.len()));

    lines.extend([
        "Acceptance summary:".to_string(),
        format!("- passed: {passed}"),
        format!("- pending: {pending}"),
        format!("- failed: {failed}"),
    ]);

    if pending > 0 || failed > 0 {
        lines.push("Open acceptance items:".to_string());
        for item in &task.acceptance {
            if item.status != "passed" {
                lines.push(format!(
                    "- [{}] {}: {} ({})",
                    item.item_type, item.id, item.description, item.status
                ));
            }
        }
    }

    lines.join("\n")
}

pub fn render_task_show(task: &TaskFile) -> String {
    let mut lines = vec![
        format!("Task: {} {}", task.id, task.title),
        format!("Status: {}", task.status),
        format!("Task file: {}", task.path.display()),
    ];

    if !task.parent_task.is_empty() {
        lines.push(format!("Parent task: {}", task.parent_task));
    }
    if !task.depends_on.is_empty() {
        lines.push(format!("Depends on: {}", task.depends_on.join(", ")));
    }

    lines.push("Description:".to_string());
    if task.description.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.push(format!("- {}", task.description));
    }

    lines.push("Planned work:".to_string());
    if task.planned_work.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.planned_work {
            lines.push(format!("- {item}"));
        }
    }

    lines.push("Context refs:".to_string());
    if task.context.refs.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.context.refs {
            lines.push(format!("- {item}"));
        }
    }

    lines.push("Context guidance:".to_string());
    if task.context.guidance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.context.guidance {
            lines.push(format!("- {item}"));
        }
    }

    lines.push("JJ binding:".to_string());
    lines.push(format!(
        "- workspace: {}",
        if task.jj.workspace.is_empty() {
            "(unset)"
        } else {
            &task.jj.workspace
        }
    ));
    lines.push(format!(
        "- change_id: {}",
        if task.jj.change_id.is_empty() {
            "(unset)"
        } else {
            &task.jj.change_id
        }
    ));
    lines.push(format!("Do checkpoints: {}", task.do_history.len()));
    lines.push(format!("Archived tries: {}", task.archived_tries.len()));
    if let Some(last) = task.do_history.last() {
        lines.push("Latest do checkpoint:".to_string());
        lines.push(format!(
            "- description: {}",
            if last.description.is_empty() {
                "(none)"
            } else {
                &last.description
            }
        ));
        lines.push(format!(
            "- workspace: {}",
            if last.workspace.is_empty() {
                "(unset)"
            } else {
                &last.workspace
            }
        ));
        lines.push(format!(
            "- change_id: {}",
            if last.change_id.is_empty() {
                "(unset)"
            } else {
                &last.change_id
            }
        ));
        lines.push(format!(
            "- recorded_at: {}",
            if last.recorded_at.is_empty() {
                "(unset)"
            } else {
                &last.recorded_at
            }
        ));
    }

    lines.push("Acceptance:".to_string());
    if task.acceptance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.acceptance {
            let mut detail = String::new();
            if !item.command.is_empty() {
                detail = format!(" command={}", item.command);
            } else if !item.auditor_profile.is_empty() {
                detail = format!(" auditor={}", item.auditor_profile);
            }
            lines.push(format!(
                "- [{}] {}: {}{} status={}",
                item.item_type, item.id, item.description, detail, item.status
            ));
        }
    }

    lines.join("\n")
}

pub fn render_close_result(result: &CloseResult) -> String {
    let mut lines = vec![
        format!("Task close result: {}", result.task_id),
        format!("Closed: {}", if result.closed { "yes" } else { "no" }),
    ];

    if !result.note.is_empty() {
        lines.push(format!("Close note: {}", result.note));
    }

    lines.push("Programmatic acceptance:".to_string());
    if result.passed_programmatic.is_empty() && result.failed_programmatic.is_empty() {
        lines.push("- none".to_string());
    } else {
        for id in &result.passed_programmatic {
            lines.push(format!("- passed: {id}"));
        }
        for id in &result.failed_programmatic {
            lines.push(format!("- failed: {id}"));
        }
    }

    if !result.pending_audited.is_empty() {
        lines.push("Audited acceptance still required:".to_string());
        for id in &result.pending_audited {
            lines.push(format!("- {id}"));
        }
    }

    lines.join("\n")
}

pub fn render_audit_result(result: &AuditResult) -> String {
    let mut lines = vec![
        format!("Task audit result: {}", result.task_id),
        format!("Task: {} {}", result.task_id, result.task_title),
        format!("Task status: {}", result.task_status),
        format!("Acceptance: {}", result.acceptance_id),
        format!(
            "Acceptance description: {}",
            if result.acceptance_description.is_empty() {
                "(none)"
            } else {
                &result.acceptance_description
            }
        ),
        format!("Verdict: {}", result.verdict),
        format!("Auditor profile: {}", result.auditor_profile),
        format!("JJ change: {}", result.jj_change_id),
        format!(
            "Git commit: {}",
            if result.git_commit.is_empty() {
                "(none)"
            } else {
                &result.git_commit
            }
        ),
        format!("Created at: {}", result.created_at),
        "Reviewed refs:".to_string(),
    ];
    if result.reviewed_refs.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &result.reviewed_refs {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Context guidance:".to_string());
    if result.context_guidance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &result.context_guidance {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Planned work:".to_string());
    if result.planned_work.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &result.planned_work {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Reviewer summary:".to_string());
    lines.push(format!(
        "- {}",
        if result.summary.is_empty() {
            "(none)"
        } else {
            &result.summary
        }
    ));
    lines.push(format!("Artifact: {}", result.artifact_path.display()));
    lines.join("\n")
}

pub fn render_cancel_result(result: &CancelResult) -> String {
    let mut lines = vec![
        format!("Task cancel result: {}", result.task_id),
        format!("Deleted: {}", if result.deleted { "yes" } else { "no" }),
        format!("Archived: {}", if result.archived { "yes" } else { "no" }),
        format!("Task path: {}", result.task_path.display()),
    ];

    if let Some(path) = &result.archive_path {
        lines.push(format!("Archive path: {}", path.display()));
    }
    if result.cascaded_task_ids.is_empty() {
        lines.push("Cascaded tasks: (none)".to_string());
    } else {
        lines.push(format!(
            "Cascaded tasks: {}",
            result.cascaded_task_ids.join(", ")
        ));
    }
    if result.cleared_workspaces.is_empty() {
        lines.push("Cleared workspaces: (none)".to_string());
    } else {
        lines.push(format!(
            "Cleared workspaces: {}",
            result.cleared_workspaces.join(", ")
        ));
    }

    lines.join("\n")
}
