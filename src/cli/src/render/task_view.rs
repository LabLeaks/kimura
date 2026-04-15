/**
@module KIMURA.EDGE.RENDER.TASK_VIEW
Renders task inspection and cancel outputs from owned task-view read models instead of restitching task, runtime, and graph state ad hoc.
*/
// @fileimplements KIMURA.EDGE.RENDER.TASK_VIEW
use crate::model::CancelResult;
use crate::task_view::{TaskShowView, TaskStatusView};

use super::task_view_projection::{
    project_task_show_view, project_task_status_view, ProjectedTaskView, TaskViewRow,
};

fn render_projected_rows(lines: &mut Vec<String>, rows: &[TaskViewRow]) {
    for row in rows {
        match row {
            TaskViewRow::Text(value) => lines.push(value.clone()),
            TaskViewRow::Bullet(value) => lines.push(format!("- {value}")),
            TaskViewRow::KeyValue(label, value) => lines.push(format!("{label}: {value}")),
        }
    }
}

fn render_projected_task_view(view: &ProjectedTaskView) -> String {
    let mut lines = Vec::new();
    render_projected_rows(&mut lines, &view.intro);
    for section in &view.sections {
        lines.push(format!("{}:", section.heading));
        render_projected_rows(&mut lines, &section.rows);
    }
    lines.join("\n")
}

pub fn render_active_task_status(workspace_name: &str, view: &TaskStatusView) -> String {
    [
        format!("Workspace: {workspace_name}"),
        format!("Active task: {}", view.task.id),
        String::new(),
        render_task_status(view),
    ]
    .join("\n")
}

pub fn render_no_active_task_status(workspace_name: &str) -> String {
    format!("No active kimura task for workspace: {workspace_name}")
}

pub fn render_paused_task_status(workspace_name: &str, view: &TaskStatusView) -> String {
    [
        format!("Workspace: {workspace_name}"),
        format!("Paused task: {}", view.task.id),
        String::new(),
        render_task_status(view),
    ]
    .join("\n")
}

pub fn render_task_status(view: &TaskStatusView) -> String {
    render_projected_task_view(&project_task_status_view(view))
}

pub fn render_task_show(view: &TaskShowView) -> String {
    render_projected_task_view(&project_task_show_view(view))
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
