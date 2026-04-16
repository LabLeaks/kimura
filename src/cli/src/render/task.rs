/**
@module KIMURA.EDGE.RENDER.TASK_LIFECYCLE
Renders task lifecycle entry and execution-brief surfaces for start, pause, resume, and fork.
*/
// @fileimplements KIMURA.EDGE.RENDER.TASK_LIFECYCLE
use crate::model::{TaskFile, TaskForkResult, TaskPauseResult, TaskStartResult};

fn push_scalar_section(lines: &mut Vec<String>, header: &str, value: &str) {
    lines.push(header.to_string());
    if value.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.push(format!("- {value}"));
    }
}

fn push_list_section(lines: &mut Vec<String>, header: &str, items: &[String]) {
    lines.push(header.to_string());
    if items.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in items {
            lines.push(format!("- {item}"));
        }
    }
}

fn render_acceptance_item(item: &crate::model::AcceptanceItem) -> String {
    let detail = if !item.command.is_empty() {
        format!(" command={}", item.command)
    } else if !item.reviewer_profile.is_empty() {
        format!(" reviewer={}", item.reviewer_profile)
    } else {
        String::new()
    };
    format!(
        "- [{}] {}: {}{} status={}",
        item.kind(),
        item.id,
        item.description,
        detail,
        item.status
    )
}

fn push_acceptance_section(lines: &mut Vec<String>, task: &TaskFile) {
    lines.push("Acceptance contract:".to_string());
    if task.acceptance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.extend(task.acceptance.iter().map(render_acceptance_item));
    }
}

fn execution_brief_header(task: &TaskFile) -> Vec<String> {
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
    lines
}

pub fn render_execution_brief(task: &TaskFile) -> String {
    let mut lines = execution_brief_header(task);
    lines.push(String::new());
    push_scalar_section(&mut lines, "Description:", &task.description);
    push_list_section(&mut lines, "Planned work:", &task.planned_work);
    push_list_section(&mut lines, "Context refs:", &task.context.refs);
    push_list_section(&mut lines, "Context guidance:", &task.context.guidance);
    push_acceptance_section(&mut lines, task);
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
