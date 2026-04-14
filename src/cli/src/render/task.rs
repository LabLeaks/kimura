use crate::model::{
    AcceptResult, AcceptanceStatus, CancelResult, CheckResult, LocalMode, LocalRuntimeState,
    ReviewPacket, RollupResult, TaskFile, TaskForkResult, TaskPauseResult, TaskStartResult,
};

fn render_task_list_section(lines: &mut Vec<String>, heading: &str, tasks: &[TaskFile]) {
    lines.push(format!("{heading}:"));
    if tasks.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for task in tasks {
            lines.push(format!("- {} {} ({})", task.id, task.title, task.status));
        }
    }
}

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
    lines.push("Acceptance contract:".to_string());
    if task.acceptance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.acceptance {
            let mut detail = String::new();
            if !item.command.is_empty() {
                detail = format!(" command={}", item.command);
            } else if !item.reviewer_profile.is_empty() {
                detail = format!(" reviewer={}", item.reviewer_profile);
            }
            lines.push(format!(
                "- [{}] {}: {}{} status={}",
                item.kind(),
                item.id,
                item.description,
                detail,
                item.status
            ));
        }
    }
    lines.join("\n")
}

pub fn render_task_create_result(task: &TaskFile, title: &str) -> String {
    [
        format!("Created task {}: {}", task.id, title),
        task.path.display().to_string(),
    ]
    .join("\n")
}

pub fn render_task_start_result(result: &TaskStartResult) -> String {
    [
        format!(
            "Started task {} in workspace {}",
            result.task.id, result.task.jj.workspace
        ),
        format!("Workspace root: {}", result.workspace_root.display()),
        format!(
            "Session credential path: {}",
            result.session_credential_path.display()
        ),
        String::new(),
        render_execution_brief(&result.task),
    ]
    .join("\n")
}

pub fn render_task_pause_result(result: &TaskPauseResult) -> String {
    [
        format!(
            "Paused task {} in workspace {}",
            result.task.id, result.task.jj.workspace
        ),
        format!("Workspace root: {}", result.workspace_root.display()),
        String::new(),
        render_execution_brief(&result.task),
    ]
    .join("\n")
}

pub fn render_task_fork_result(result: &TaskForkResult) -> String {
    [
        format!(
            "Forked task {} into task {}",
            result.source_task_id, result.task.id
        ),
        format!("Workspace root: {}", result.workspace_root.display()),
        String::new(),
        render_execution_brief(&result.task),
    ]
    .join("\n")
}

pub fn render_task_resume_result(result: &TaskStartResult) -> String {
    [
        format!(
            "Resumed task {} in workspace {}",
            result.task.id, result.task.jj.workspace
        ),
        format!("Workspace root: {}", result.workspace_root.display()),
        format!(
            "Session credential path: {}",
            result.session_credential_path.display()
        ),
        String::new(),
        render_execution_brief(&result.task),
    ]
    .join("\n")
}

pub fn render_active_task_status(
    workspace_name: &str,
    task: &TaskFile,
    current_execution: Option<&LocalRuntimeState>,
    live_descendants: &[TaskFile],
    rolled_up_descendants: &[TaskFile],
) -> String {
    [
        format!("Workspace: {workspace_name}"),
        format!("Active task: {}", task.id),
        String::new(),
        render_task_status(
            task,
            current_execution,
            live_descendants,
            rolled_up_descendants,
        ),
    ]
    .join("\n")
}

pub fn render_no_active_task_status(workspace_name: &str) -> String {
    format!("No active kimura task for workspace: {workspace_name}")
}

pub fn render_paused_task_status(
    workspace_name: &str,
    task: &TaskFile,
    current_execution: Option<&LocalRuntimeState>,
    live_descendants: &[TaskFile],
    rolled_up_descendants: &[TaskFile],
) -> String {
    [
        format!("Workspace: {workspace_name}"),
        format!("Paused task: {}", task.id),
        String::new(),
        render_task_status(
            task,
            current_execution,
            live_descendants,
            rolled_up_descendants,
        ),
    ]
    .join("\n")
}

fn render_current_execution_node(lines: &mut Vec<String>, state: &LocalRuntimeState) {
    lines.push("Current execution node:".to_string());
    let label = match state.mode {
        LocalMode::Do => format!("do:{}", state.node_id),
        LocalMode::Try => format!("try:{}", state.node_id),
    };
    let mut line = format!(
        "- {} {}",
        label,
        if state.description.is_empty() {
            "(none)"
        } else {
            &state.description
        }
    );
    if state.mode == LocalMode::Try && !state.parent_node_id.is_empty() {
        line.push_str(&format!(" parent={}", state.parent_node_id));
    }
    lines.push(line);
}

fn render_do_history(lines: &mut Vec<String>, task: &TaskFile) {
    lines.push("Mainline do history:".to_string());
    if task.do_history.is_empty() {
        lines.push("- (none)".to_string());
        return;
    }
    for checkpoint in &task.do_history {
        lines.push(format!(
            "- do:{} {}",
            checkpoint.id,
            if checkpoint.description.is_empty() {
                "(none)"
            } else {
                &checkpoint.description
            }
        ));
    }
}

fn render_archived_tries(lines: &mut Vec<String>, task: &TaskFile) {
    lines.push("Archived tries:".to_string());
    if task.archived_tries.is_empty() {
        lines.push("- (none)".to_string());
        return;
    }
    for archived in &task.archived_tries {
        let mut line = format!(
            "- try:{} {}",
            archived.id,
            if archived.description.is_empty() {
                "(none)"
            } else {
                &archived.description
            }
        );
        if !archived.parent_node_id.is_empty() {
            line.push_str(&format!(" parent={}", archived.parent_node_id));
        }
        lines.push(line);
    }
}

fn render_redoable_undone_do(lines: &mut Vec<String>, task: &TaskFile) {
    if task.redoable_undone_do.id.is_empty() {
        return;
    }
    lines.push("Redoable undone do:".to_string());
    lines.push(format!(
        "- do:{} {}",
        task.redoable_undone_do.id,
        if task.redoable_undone_do.description.is_empty() {
            "(none)"
        } else {
            &task.redoable_undone_do.description
        }
    ));
}

pub fn render_task_status(
    task: &TaskFile,
    current_execution: Option<&LocalRuntimeState>,
    live_descendants: &[TaskFile],
    rolled_up_descendants: &[TaskFile],
) -> String {
    let mut passed = 0usize;
    let mut pending = 0usize;
    let mut failed = 0usize;
    for item in &task.acceptance {
        match item.status {
            AcceptanceStatus::Passed => passed += 1,
            AcceptanceStatus::Failed => failed += 1,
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
    if let Some(state) = current_execution {
        render_current_execution_node(&mut lines, state);
    }
    render_do_history(&mut lines, task);
    render_archived_tries(&mut lines, task);
    render_redoable_undone_do(&mut lines, task);

    lines.extend([
        "Acceptance contract summary:".to_string(),
        format!("- passed: {passed}"),
        format!("- pending: {pending}"),
        format!("- failed: {failed}"),
    ]);

    if pending > 0 || failed > 0 {
        lines.push("Open acceptance-contract items:".to_string());
        for item in &task.acceptance {
            if item.status != AcceptanceStatus::Passed {
                lines.push(format!(
                    "- [{}] {}: {} ({})",
                    item.kind(),
                    item.id,
                    item.description,
                    item.status
                ));
            }
        }
    }

    render_task_list_section(&mut lines, "Live subtasks", live_descendants);
    if !rolled_up_descendants.is_empty() {
        render_task_list_section(&mut lines, "Rolled-up descendants", rolled_up_descendants);
    }

    lines.join("\n")
}

pub fn render_task_show(
    task: &TaskFile,
    live_descendants: &[TaskFile],
    rolled_up_descendants: &[TaskFile],
) -> String {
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

    lines.push("Acceptance contract:".to_string());
    if task.acceptance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &task.acceptance {
            let mut detail = String::new();
            if !item.command.is_empty() {
                detail = format!(" command={}", item.command);
            } else if !item.reviewer_profile.is_empty() {
                detail = format!(" reviewer={}", item.reviewer_profile);
            }
            lines.push(format!(
                "- [{}] {}: {}{} status={}",
                item.kind(),
                item.id,
                item.description,
                detail,
                item.status
            ));
        }
    }

    render_task_list_section(&mut lines, "Live subtasks", live_descendants);
    if !rolled_up_descendants.is_empty() {
        render_task_list_section(&mut lines, "Rolled-up descendants", rolled_up_descendants);
    }

    lines.join("\n")
}

pub fn render_rollup_result(result: &RollupResult) -> String {
    let mut lines = vec![
        format!("Task rollup result: {}", result.rollup_id),
        format!("Included tasks: {}", result.task_ids.join(", ")),
        format!("Base: {}", result.base_revision),
        format!("Result change: {}", result.result_change_id),
        format!("Result commit: {}", result.result_commit_id),
        format!("Workspace: {}", result.workspace),
        format!("Workspace root: {}", result.workspace_root.display()),
        format!("Record: {}", result.record_path.display()),
    ];

    if let Some(target_task_id) = &result.target_task_id {
        lines.push(format!("Target task: {target_task_id}"));
    }

    lines.push("Archived tasks:".to_string());
    for task_id in &result.archived_task_ids {
        lines.push(format!("- {task_id}"));
    }

    lines.join("\n")
}

pub fn render_check_result(result: &CheckResult) -> String {
    let mut lines = vec![
        format!("Task check result: {}", result.task_id),
        format!(
            "Ready to accept: {}",
            if result.ready_to_accept { "yes" } else { "no" }
        ),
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
            lines.push(render_review_packet(packet));
        }
    }

    lines.join("\n")
}

pub fn render_accept_result(result: &AcceptResult) -> String {
    let mut lines = vec![
        format!("Task accept result: {}", result.task_id),
        format!("Accepted: {}", if result.accepted { "yes" } else { "no" }),
    ];

    if !result.note.is_empty() {
        lines.push(format!("Accept note: {}", result.note));
    }

    if result.check_required {
        lines.push("Task check required: rerun `kimura task check` before accepting.".to_string());
    }
    if result.stale_check {
        lines.push("Checked task state is stale: rerun `kimura task check` before accepting.".to_string());
    }

    lines.push("Checks:".to_string());
    if result.passed_checks.is_empty() && result.failed_checks.is_empty() {
        lines.push("- none".to_string());
    } else {
        for id in &result.passed_checks {
            lines.push(format!("- passed: {id}"));
        }
        for id in &result.failed_checks {
            lines.push(format!("- failed: {id}"));
        }
    }

    if !result.pending_reviews.is_empty() {
        lines.push("Missing privileged approvals:".to_string());
        for id in &result.pending_reviews {
            lines.push(format!("- {id}"));
        }
    }

    lines.join("\n")
}

pub fn render_review_packet(result: &ReviewPacket) -> String {
    let mut lines = vec![
        format!("Task check packet: {}", result.task_id),
        format!("Task: {} {}", result.task_id, result.task_title),
        format!("Task status: {}", result.task_status),
        format!("Review: {}", result.review_id),
        format!(
            "Review description: {}",
            if result.review_description.is_empty() {
                "(none)"
            } else {
                &result.review_description
            }
        ),
        format!("Reviewer profile: {}", result.reviewer_profile),
        format!("JJ change: {}", result.jj_change_id),
        format!(
            "Git commit: {}",
            if result.git_commit.is_empty() {
                "(none)"
            } else {
                &result.git_commit
            }
        ),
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
