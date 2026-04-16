/*
@module KIMURA.EDGE.RENDER.TASK_LAUNCH
Renders task work and review launch surfaces from shared task-launch results without re-deriving runner-specific behavior.
*/
// @fileimplements KIMURA.EDGE.RENDER.TASK_LAUNCH
use crate::render::task::render_execution_brief;
use crate::task_launch_types::{TaskLaunchKind, TaskLaunchResult, TaskLaunchSurface};

fn launch_label(kind: &TaskLaunchKind) -> String {
    match kind {
        TaskLaunchKind::Preset(name) => format!("preset {name}"),
        TaskLaunchKind::Command => "custom command".to_string(),
    }
}

fn surface_label(surface: TaskLaunchSurface) -> &'static str {
    match surface {
        TaskLaunchSurface::Work => "work",
        TaskLaunchSurface::Review => "review",
    }
}

pub fn render_task_launch_result(result: &TaskLaunchResult) -> String {
    [
        format!(
            "Task {}: {} using {} in workspace {}",
            surface_label(result.surface),
            result.activation.task.id,
            launch_label(&result.launch),
            result.activation.task.jj.workspace
        ),
        format!(
            "Workspace root: {}",
            result.activation.workspace_root.display()
        ),
        format!("Session id: {}", result.activation.session_id.as_str()),
        String::new(),
        render_execution_brief(&result.activation.task),
    ]
    .join("\n")
}
