/**
@module KIMURA.EDGE.RENDER.WATCH
Renders watcher control and watcher-status outputs from runtime watch state.
*/
// @fileimplements KIMURA.EDGE.RENDER.WATCH
use crate::model::{WatchStartResult, WatchStatusResult, WatchStopResult};

use super::local::execution_authorization_status_lines;

pub fn render_watch_status(result: &WatchStatusResult) -> String {
    let mut lines = execution_authorization_status_lines(&result.execution_authorization_status);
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
