/**
@module KIMURA.EDGE.RENDER.TASK_LIFECYCLE
Renders task lifecycle entry and execution-brief surfaces for start, pause, resume, and fork.
*/
// @fileimplements KIMURA.EDGE.RENDER.TASK_LIFECYCLE
use crate::model::{TaskFile, TaskForkResult, TaskPauseResult, TaskStartResult};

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
