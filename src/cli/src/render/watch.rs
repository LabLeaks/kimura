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
            result.lease_status.lease_path.display()
        ),
        format!(
            "Active task: {}",
            if result.lease_status.active_task_id.is_empty() {
                "(none)".to_string()
            } else {
                result.lease_status.active_task_id.clone()
            }
        ),
        format!(
            "Protected writes authorized: {}",
            if result.lease_status.writes_authorized {
                "yes"
            } else {
                "no"
            }
        ),
        format!(
            "Authorization signature valid: {}",
            if result.lease_status.signature_valid {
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
        if !state.session_additions.is_empty() {
            lines.push(format!(
                "Session additions: {}",
                state.session_additions.join(", ")
            ));
        }
        if !state.session_ignores.is_empty() {
            lines.push(format!(
                "Session ignores: {}",
                state.session_ignores.join(", ")
            ));
        }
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

    if let Some(lease) = &result.lease_status.lease {
        lines.push("Active task-workspace authorization: yes".to_string());
        if !lease.task_id.is_empty() {
            lines.push(format!("Authorized task: {}", lease.task_id));
        }
        if !lease.session_id.is_empty() {
            lines.push(format!("Session id: {}", lease.session_id));
        }
        if !lease.workspace_root.is_empty() {
            lines.push(format!("Workspace root: {}", lease.workspace_root));
        }
        lines.push(format!(
            "Authorized mode: {}",
            match lease.mode {
                crate::model::LocalMode::Do => "do",
                crate::model::LocalMode::Try => "try",
            }
        ));
        if !lease.description.is_empty() {
            lines.push(format!("Authorization description: {}", lease.description));
        }
        if !lease.authorized_at.is_empty() {
            lines.push(format!("Authorized at: {}", lease.authorized_at));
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

pub fn render_watch_scope_list(scopes: &[String]) -> String {
    let mut lines = vec!["Protected watch scopes:".to_string()];
    if scopes.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for scope in scopes {
            lines.push(format!("- {scope}"));
        }
    }
    lines.join("\n")
}

pub fn render_watch_scope_add_result(scopes: &[String]) -> String {
    [
        "Updated protected watch scopes.".to_string(),
        String::new(),
        render_watch_scope_list(scopes),
    ]
    .join("\n")
}

pub fn render_watch_scope_remove_result(scopes: &[String]) -> String {
    [
        "Updated protected watch scopes.".to_string(),
        String::new(),
        render_watch_scope_list(scopes),
    ]
    .join("\n")
}

pub fn render_watch_scope_list_result(scopes: &[String]) -> String {
    render_watch_scope_list(scopes)
}
