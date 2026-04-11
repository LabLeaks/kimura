use crate::model::{LeaseStatusResult, LocalMode, LocalStatusResult, TryArchiveResult};

pub fn render_lease_status(result: &LeaseStatusResult) -> String {
    let mut lines = vec![
        format!("Workspace: {}", result.workspace),
        format!("Lease file: {}", result.lease_path.display()),
        format!(
            "Active task: {}",
            if result.active_task_id.is_empty() {
                "(none)".to_string()
            } else {
                result.active_task_id.clone()
            }
        ),
        format!(
            "Protected writes authorized: {}",
            if result.writes_authorized { "yes" } else { "no" }
        ),
    ];

    if let Some(lease) = &result.lease {
        lines.push("Active do lease: yes".to_string());
        if !lease.task_id.is_empty() {
            lines.push(format!("Lease task: {}", lease.task_id));
        }
        if !lease.description.is_empty() {
            lines.push(format!("Lease description: {}", lease.description));
        }
        if !lease.acquired_at.is_empty() {
            lines.push(format!("Lease acquired at: {}", lease.acquired_at));
        }
    } else {
        lines.push("Active do lease: no".to_string());
    }

    lines.join("\n")
}

pub fn render_local_status(result: &LocalStatusResult) -> String {
    let mut lines = vec![
        format!("Workspace: {}", result.workspace),
        format!("Local state file: {}", result.state_path.display()),
        format!(
            "Active task: {}",
            if result.active_task_id.is_empty() {
                "(none)".to_string()
            } else {
                result.active_task_id.clone()
            }
        ),
    ];

    if let Some(state) = &result.state {
        lines.push(format!(
            "Active local mode: {}",
            match state.mode {
                LocalMode::Do => "do",
                LocalMode::Try => "try",
            }
        ));
        if !state.description.is_empty() {
            lines.push(format!("Local description: {}", state.description));
        }
        if !state.started_at.is_empty() {
            lines.push(format!("Local started at: {}", state.started_at));
        }
        if !state.try_origin_commit_id.is_empty() {
            lines.push(format!("Try origin: {}", state.try_origin_commit_id));
        }
    } else {
        lines.push("Active local mode: (none)".to_string());
    }

    lines.join("\n")
}

pub fn render_try_archive_result(result: &TryArchiveResult) -> String {
    let mut lines = vec![
        format!("Archived try: {}", result.try_id),
        format!("Metadata: {}", result.metadata_path.display()),
    ];
    if !result.change_id.is_empty() {
        lines.push(format!("Change: {}", result.change_id));
    }
    if !result.commit_id.is_empty() {
        lines.push(format!("Commit: {}", result.commit_id));
    }
    lines.join("\n")
}
