use crate::error::{TaskStateError, TjjError, UsageError};

fn render_usage_error(error: &UsageError) -> String {
    format!("Usage error: {error}")
}

fn render_task_state_error(error: &TaskStateError) -> String {
    match error {
        TaskStateError::NotFound { task_id } => {
            format!("Task not found: {task_id}\nHint: run `tjj task show <task-id>` with an existing task id.")
        }
        TaskStateError::DuplicateId { task_id } => {
            format!("Multiple task files exist for {task_id}\nHint: clean up duplicate task ids before continuing.")
        }
        TaskStateError::TemplateNotFound { template } => format!(
            "Template not found: {template}\nHint: run `tjj template list`, or create it with `tjj template create <name>`."
        ),
        TaskStateError::LiveDescendants {
            task_id,
            descendant_ids,
        } => format!(
            "Task {task_id} still has live descendant tasks: {descendant_ids}\nHint: accept and roll up descendant work before accepting the parent task."
        ),
        _ => error.to_string(),
    }
}

pub fn render_error(error: &TjjError) -> String {
    match error {
        TjjError::Usage(usage) => render_usage_error(usage),
        TjjError::TaskState(task_state) => render_task_state_error(task_state),
        TjjError::TemplateAlreadyExists { path } => format!(
            "Template already exists: {}\nHint: open it with `tjj template show <name> --open`, or choose a new template name.",
            path.display()
        ),
        TjjError::EditorNotConfigured => {
            "No editor configured.\nHint: set `VISUAL` or `EDITOR`, or omit `--open`.".to_string()
        }
        _ => error.to_string(),
    }
}
