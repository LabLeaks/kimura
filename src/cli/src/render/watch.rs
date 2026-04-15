/**
@module KIMURA.EDGE.RENDER.WATCH
Renders watcher control and watcher-status outputs from runtime watch state.
*/
// @implements KIMURA.EDGE.RENDER.WATCH
use crate::model::{WatchStartResult, WatchStatusResult, WatchStopResult};

pub fn render_watch_status(result: &WatchStatusResult) -> String {
    let mut lines = vec![
        format!("Workspace: {}", result.workspace),
        format!(
            "Watcher running: {}",
            if result.running { "yes" } else { "no" }
        ),
        format!("State file: {}", result.state_path.display()),
        format!("Stop file: {}", result.stop_path.display()),
        format!(
            "Authorization file: {}",
            result
                .execution_authorization_status
                .authorization_path
                .display()
        ),
        format!(
            "Active task: {}",
            if result
                .execution_authorization_status
                .active_task_id
                .is_empty()
            {
                "(none)".to_string()
            } else {
                result.execution_authorization_status.active_task_id.clone()
            }
        ),
        format!(
            "Workspace writes authorized: {}",
            if result.execution_authorization_status.writes_authorized {
                "yes"
            } else {
                "no"
            }
        ),
        format!(
            "Authorization signature valid: {}",
            if result.execution_authorization_status.signature_valid {
                "yes"
            } else {
                "no"
            }
        ),
    ];

    if result.stop_requested {
        lines.push("Stop requested: yes".to_string());
    }

    if let Some(state) = &result.state {
        lines.push(format!("PID: {}", state.pid));
        lines.push(format!("Poll interval: {} ms", state.poll_interval_ms));
        lines.push(format!("Started at: {}", state.started_at));
        lines.push(format!("Heartbeat at: {}", state.heartbeat_at));
        if !state.last_restore_at.is_empty() {
            lines.push(format!("Last restore at: {}", state.last_restore_at));
        }
        if !state.last_restore_paths.is_empty() {
            lines.push(format!(
                "Last restore paths: {}",
                state.last_restore_paths.join(", ")
            ));
        }
    }

    if let Some(authorization) = &result.execution_authorization_status.authorization {
        lines.push("Active task-workspace authorization: yes".to_string());
        if !authorization.task_id.is_empty() {
            lines.push(format!("Authorized task: {}", authorization.task_id));
        }
        if !authorization.session_id.is_empty() {
            lines.push(format!("Session id: {}", authorization.session_id));
        }
        if !authorization.workspace_root.is_empty() {
            lines.push(format!("Workspace root: {}", authorization.workspace_root));
        }
        lines.push(format!(
            "Authorized mode: {}",
            match authorization.mode {
                crate::model::LocalMode::Do => "do",
                crate::model::LocalMode::Try => "try",
            }
        ));
        if !authorization.description.is_empty() {
            lines.push(format!(
                "Authorization description: {}",
                authorization.description
            ));
        }
        if !authorization.authorized_at.is_empty() {
            lines.push(format!("Authorized at: {}", authorization.authorized_at));
        }
    } else {
        lines.push("Active task-workspace authorization: no".to_string());
    }

    lines.join("\n")
}

pub fn render_watch_start_result(result: &WatchStartResult) -> String {
    let mut lines = Vec::new();
    if result.already_running {
        lines.push(format!(
            "Watcher already running for workspace {}",
            result.status.workspace
        ));
    } else {
        lines.push(format!(
            "Started watcher for workspace {}",
            result.status.workspace
        ));
    }
    lines.push(String::new());
    lines.push(render_watch_status(&result.status));
    lines.join("\n")
}

pub fn render_watch_stop_result(result: &WatchStopResult) -> String {
    let mut lines = vec![format!(
        "{} watcher for workspace {}",
        if result.stopped {
            "Stopped"
        } else {
            "Watcher not stopped"
        },
        result.status.workspace
    )];
    lines.push(String::new());
    lines.push(render_watch_status(&result.status));
    lines.join("\n")
}
