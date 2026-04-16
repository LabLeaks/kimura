/**
@module KIMURA.EDGE.RENDER.WATCH
Renders watcher control and watcher-status outputs from runtime watch state.
*/
// @fileimplements KIMURA.EDGE.RENDER.WATCH
use crate::model::{WatchStartResult, WatchStatusResult, WatchStopResult};

use super::local::execution_authorization_status_lines;

fn is_repo_scope(scope: &str) -> bool {
    scope == "repo"
}

pub fn render_watch_status(result: &WatchStatusResult) -> String {
    let mut lines =
        if let Some(execution_authorization_status) = &result.execution_authorization_status {
            let mut lines = execution_authorization_status_lines(execution_authorization_status);
            lines.splice(
                1..1,
                [
                    format!(
                        "Watcher running: {}",
                        if result.running { "yes" } else { "no" }
                    ),
                    format!("State file: {}", result.state_path.display()),
                    format!("Stop file: {}", result.stop_path.display()),
                ],
            );
            lines
        } else {
            vec![
                format!("Scope: {}", result.scope),
                format!(
                    "Watcher running: {}",
                    if result.running { "yes" } else { "no" }
                ),
                format!("State file: {}", result.state_path.display()),
                format!("Stop file: {}", result.stop_path.display()),
            ]
        };

    if result.stop_requested {
        lines.push("Stop requested: yes".to_string());
    }

    if let Some(state) = &result.state {
        lines.push(format!("PID: {}", state.pid));
        lines.push(format!("Poll interval: {} ms", state.poll_interval_ms));
        lines.push(format!("Started at: {}", state.started_at));
        lines.push(format!("Heartbeat at: {}", state.heartbeat_at));
        if is_repo_scope(&result.scope) {
            lines.push(format!(
                "Observed workspaces: {}",
                if state.observed_workspaces.is_empty() {
                    "(none)".to_string()
                } else {
                    state.observed_workspaces.join(", ")
                }
            ));
        }
        if !state.last_restore_at.is_empty() {
            lines.push(format!("Last restore at: {}", state.last_restore_at));
        }
        if !state.last_restore_workspace.is_empty() {
            lines.push(format!(
                "Last restore workspace: {}",
                state.last_restore_workspace
            ));
        }
        if !state.last_restore_paths.is_empty() {
            lines.push(format!(
                "Last restore paths: {}",
                state.last_restore_paths.join(", ")
            ));
        }
    }

    lines.join("\n")
}

pub fn render_watch_start_result(result: &WatchStartResult) -> String {
    let mut lines = Vec::new();
    if is_repo_scope(&result.status.scope) {
        lines.push(if result.already_running {
            "Repo watcher already running".to_string()
        } else {
            "Started repo watcher".to_string()
        });
    } else {
        lines.push(if result.already_running {
            format!(
                "Watcher already running for workspace {}",
                result.status.scope
            )
        } else {
            format!("Started watcher for workspace {}", result.status.scope)
        });
    }
    lines.push(String::new());
    lines.push(render_watch_status(&result.status));
    lines.join("\n")
}

pub fn render_watch_stop_result(result: &WatchStopResult) -> String {
    let mut lines = vec![if is_repo_scope(&result.status.scope) {
        if result.stopped {
            "Stopped repo watcher".to_string()
        } else {
            "Repo watcher not stopped".to_string()
        }
    } else {
        format!(
            "{} watcher for workspace {}",
            if result.stopped {
                "Stopped"
            } else {
                "Watcher not stopped"
            },
            result.status.scope
        )
    }];
    lines.push(String::new());
    lines.push(render_watch_status(&result.status));
    lines.join("\n")
}
