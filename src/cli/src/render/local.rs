/**
@module KIMURA.EDGE.RENDER.LOCAL_EXECUTION
Renders local-execution command results for do, try, done, undo, and redo.
*/
// @fileimplements KIMURA.EDGE.RENDER.LOCAL_EXECUTION
use crate::model::{
    DoCheckpoint, DoCommandResult, DoneCommandResult, ExecutionAuthorizationStatusResult,
    LocalExecutionHeader, LocalMode, LocalStatusResult, TryArchiveResult, TryCommandResult,
    UndoCommandResult,
};

pub(super) fn execution_authorization_status_lines(
    result: &ExecutionAuthorizationStatusResult,
) -> Vec<String> {
    let mut lines = vec![
        format!("Workspace: {}", result.workspace),
        format!(
            "Authorization file: {}",
            result.authorization_path.display()
        ),
        format!(
            "Active task: {}",
            if result.active_task_id.is_empty() {
                "(none)".to_string()
            } else {
                result.active_task_id.clone()
            }
        ),
        format!(
            "Workspace writes authorized: {}",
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

    if let Some(authorization) = &result.authorization {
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
                LocalMode::Do => "do",
                LocalMode::Try => "try",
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

    lines
}

pub fn render_execution_authorization_status(
    result: &ExecutionAuthorizationStatusResult,
) -> String {
    execution_authorization_status_lines(result).join("\n")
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
        if !state.origin_commit_id.is_empty() {
            lines.push(format!("Origin commit: {}", state.origin_commit_id));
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

pub fn render_local_execution_header(header: &LocalExecutionHeader) -> String {
    let lines = [
        "Current execution focus".to_string(),
        format!("Task: {} {}", header.task_id, header.task_title),
        format!(
            "Mode: {}",
            match header.mode {
                LocalMode::Do => "do",
                LocalMode::Try => "try",
            }
        ),
        format!("Workspace: {}", header.workspace),
        format!(
            "Current jj change: {}",
            if header.task_change_id.is_empty() {
                "(unset)".to_string()
            } else {
                header.task_change_id.clone()
            }
        ),
        format!(
            "Local intent: {}",
            if header.local_intent.is_empty() {
                "(none)".to_string()
            } else {
                header.local_intent.clone()
            }
        ),
    ];
    lines.join("\n")
}

pub fn render_do_checkpoint(checkpoint: &DoCheckpoint) -> String {
    let mut lines = vec![format!("Recorded do checkpoint: {}", checkpoint.id)];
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
    sections.push(render_local_execution_header(&result.execution_header));
    sections.push(render_local_status(&result.local_status));
    sections.join("\n\n")
}

pub fn render_try_command_result(result: &TryCommandResult) -> String {
    let mut sections = Vec::new();
    if let Some(archived_try) = &result.archived_try {
        sections.push(render_try_archive_result(archived_try));
    }
    sections.push(result.message.clone());
    sections.push(render_local_execution_header(&result.execution_header));
    sections.push(render_local_status(&result.local_status));
    sections.join("\n\n")
}

pub fn render_done_command_result(result: &DoneCommandResult) -> String {
    [
        "Closed active do".to_string(),
        render_do_checkpoint(&result.checkpoint),
        render_local_status(&result.local_status),
        render_execution_authorization_status(&result.execution_authorization_status),
    ]
    .join("\n\n")
}

pub fn render_undo_command_result(result: &UndoCommandResult) -> String {
    let mut lines = vec![
        format!("Undid active do: {}", result.undone_do.id),
        format!(
            "Recovered title: {}",
            if result.undone_do.description.is_empty() {
                "(none)".to_string()
            } else {
                result.undone_do.description.clone()
            }
        ),
    ];
    if !result.undone_do.origin_commit_id.is_empty() {
        lines.push(format!(
            "Restored origin commit: {}",
            result.undone_do.origin_commit_id
        ));
    }
    lines.push(String::new());
    lines.push(render_local_status(&result.local_status));
    lines.push(String::new());
    lines.push(render_execution_authorization_status(
        &result.execution_authorization_status,
    ));
    lines.join("\n")
}
