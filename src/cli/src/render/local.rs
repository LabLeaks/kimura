use crate::model::{
    DoCheckpoint, DoCommandResult, DoneCommandResult, LeaseStatusResult, LocalMode,
    LocalRetrievalPacket, LocalStatusResult, TryArchiveResult, TryCommandResult,
};

pub fn render_lease_status(result: &LeaseStatusResult) -> String {
    let mut lines = vec![
        format!("Workspace: {}", result.workspace),
        format!("Authorization file: {}", result.lease_path.display()),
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
            if result.writes_authorized {
                "yes"
            } else {
                "no"
            }
        ),
        format!(
            "Authorization signature valid: {}",
            if result.signature_valid { "yes" } else { "no" }
        ),
    ];

    if let Some(lease) = &result.lease {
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
                LocalMode::Do => "do",
                LocalMode::Try => "try",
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
    let mut lines = vec![format!("Archived try: {}", result.try_id)];
    if !result.change_id.is_empty() {
        lines.push(format!("Change: {}", result.change_id));
    }
    if !result.commit_id.is_empty() {
        lines.push(format!("Commit: {}", result.commit_id));
    }
    lines.join("\n")
}

pub fn render_local_retrieval_packet(packet: &LocalRetrievalPacket) -> String {
    let mut lines = vec![
        "Local retrieval packet".to_string(),
        format!("Task: {} {}", packet.task_id, packet.task_title),
        format!("Workspace: {}", packet.workspace),
        format!(
            "Current jj change: {}",
            if packet.task_change_id.is_empty() {
                "(unset)".to_string()
            } else {
                packet.task_change_id.clone()
            }
        ),
        format!(
            "Local intent: {}",
            if packet.local_intent.is_empty() {
                "(none)".to_string()
            } else {
                packet.local_intent.clone()
            }
        ),
        "Seed files:".to_string(),
    ];
    if packet.seed_files.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &packet.seed_files {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Seed symbols:".to_string());
    if packet.seed_symbols.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &packet.seed_symbols {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Task description:".to_string());
    if packet.task_description.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.push(format!("- {}", packet.task_description));
    }
    lines.push("Planned work:".to_string());
    if packet.planned_work.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &packet.planned_work {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Context refs:".to_string());
    if packet.context_refs.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &packet.context_refs {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Context guidance:".to_string());
    if packet.context_guidance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &packet.context_guidance {
            lines.push(format!("- {item}"));
        }
    }
    lines.join("\n")
}

pub fn render_do_checkpoint(checkpoint: &DoCheckpoint) -> String {
    let mut lines = vec!["Recorded do checkpoint".to_string()];
    if !checkpoint.description.is_empty() {
        lines.push(format!("Description: {}", checkpoint.description));
    }
    if !checkpoint.workspace.is_empty() {
        lines.push(format!("Workspace: {}", checkpoint.workspace));
    }
    if !checkpoint.change_id.is_empty() {
        lines.push(format!("Change: {}", checkpoint.change_id));
    }
    if !checkpoint.recorded_at.is_empty() {
        lines.push(format!("Recorded at: {}", checkpoint.recorded_at));
    }
    lines.join("\n")
}

pub fn render_do_command_result(result: &DoCommandResult) -> String {
    let mut sections = Vec::new();
    if let Some(archived_try) = &result.archived_try {
        sections.push(render_try_archive_result(archived_try));
    }
    sections.push(result.message.clone());
    sections.push(render_local_retrieval_packet(&result.retrieval_packet));
    sections.push(render_local_status(&result.local_status));
    sections.join("\n\n")
}

pub fn render_try_command_result(result: &TryCommandResult) -> String {
    let mut sections = Vec::new();
    if let Some(archived_try) = &result.archived_try {
        sections.push(render_try_archive_result(archived_try));
    }
    sections.push(result.message.clone());
    sections.push(render_local_status(&result.local_status));
    sections.join("\n\n")
}

pub fn render_done_command_result(result: &DoneCommandResult) -> String {
    [
        "Closed active do".to_string(),
        render_do_checkpoint(&result.checkpoint),
        render_local_status(&result.local_status),
        render_lease_status(&result.lease_status),
    ]
    .join("\n\n")
}
