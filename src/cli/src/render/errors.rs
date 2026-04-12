use crate::error::{KimuraError, TaskStateError, UsageError};

fn render_usage_error(error: &UsageError) -> String {
    format!("Usage error: {error}")
}

fn render_task_state_error(error: &TaskStateError) -> String {
    match error {
        TaskStateError::NotFound { task_id } => {
            format!("Task not found: {task_id}\nHint: run `kimura task show <task-id>` with an existing task id.")
        }
        TaskStateError::DuplicateId { task_id } => {
            format!("Multiple task files exist for {task_id}\nHint: clean up duplicate task ids before continuing.")
        }
        TaskStateError::TemplateNotFound { template } => format!(
            "Template not found: {template}\nHint: run `kimura template list`, or create it with `kimura template create <name>`."
        ),
        TaskStateError::LiveDescendants {
            task_id,
            descendant_ids,
        } => format!(
            "Task {task_id} still has live descendant tasks: {descendant_ids}\nHint: accept and roll up descendant work before accepting the parent task."
        ),
        TaskStateError::TaskPausedRequiresResume { task_id, workspace } => format!(
            "Task {task_id} is paused in workspace {workspace}\nHint: use `kimura task resume {task_id}` instead of `kimura task start {task_id}`."
        ),
        _ => error.to_string(),
    }
}

pub fn render_error(error: &KimuraError) -> String {
    match error {
        KimuraError::Usage(usage) => render_usage_error(usage),
        KimuraError::TaskState(task_state) => render_task_state_error(task_state),
        KimuraError::TemplateAlreadyExists { path } => format!(
            "Template already exists: {}\nHint: open it with `kimura template show <name> --open`, or choose a new template name.",
            path.display()
        ),
        KimuraError::EditorNotConfigured => {
            "No editor configured.\nHint: set `VISUAL` or `EDITOR`, or omit `--open`.".to_string()
        }
        _ => error.to_string(),
    }
}
