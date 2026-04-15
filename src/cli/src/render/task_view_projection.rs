/**
@module KIMURA.EDGE.RENDER.TASK_VIEW.PROJECTION
Builds presentation-oriented task-view sections and row shapes so text and future HTML backends can share structure without pulling CLI wording into the semantic task view.
*/
// @fileimplements KIMURA.EDGE.RENDER.TASK_VIEW.PROJECTION
use crate::model::{AcceptanceStatus, LocalMode};
use crate::task_view::{TaskShowView, TaskStatusView};

#[derive(Debug, Clone)]
pub(super) enum TaskViewRow {
    Text(String),
    Bullet(String),
    KeyValue(&'static str, String),
}

#[derive(Debug, Clone)]
pub(super) struct TaskViewSection {
    pub(super) heading: &'static str,
    pub(super) rows: Vec<TaskViewRow>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct ProjectedTaskView {
    pub(super) intro: Vec<TaskViewRow>,
    pub(super) sections: Vec<TaskViewSection>,
}

pub(super) fn project_task_status_view(view: &TaskStatusView) -> ProjectedTaskView {
    let task = &view.task;
    let mut projected = ProjectedTaskView {
        intro: vec![
            TaskViewRow::Text(format!("Task: {} {}", task.id, task.title)),
            TaskViewRow::Text(format!("Status: {}", task.status)),
            TaskViewRow::Text(format!("Task file: {}", task.path.display())),
        ],
        sections: vec![project_jj_binding_section(task)],
    };

    if !task.parent_task.is_empty() {
        projected.intro.push(TaskViewRow::Text(format!(
            "Parent task: {}",
            task.parent_task
        )));
    }
    if !task.depends_on.is_empty() {
        projected.intro.push(TaskViewRow::Text(format!(
            "Depends on: {}",
            task.depends_on.join(", ")
        )));
    }
    if let Some(state) = view.local_status.state.as_ref() {
        projected
            .sections
            .push(project_current_execution_section(state));
    }
    projected.sections.push(project_do_history_section(task));
    projected
        .sections
        .push(project_archived_tries_section(task));
    if let Some(section) = project_redoable_undone_do_section(task) {
        projected.sections.push(section);
    }
    projected
        .sections
        .push(project_acceptance_summary_section(task));
    if let Some(section) = project_open_acceptance_items_section(task) {
        projected.sections.push(section);
    }
    projected.sections.push(project_task_list_section(
        "Live subtasks",
        &view.live_descendants,
    ));
    if !view.rolled_up_descendants.is_empty() {
        projected.sections.push(project_task_list_section(
            "Rolled-up descendants",
            &view.rolled_up_descendants,
        ));
    }
    projected
}

pub(super) fn project_task_show_view(view: &TaskShowView) -> ProjectedTaskView {
    let task = &view.task;
    let mut projected = ProjectedTaskView {
        intro: vec![
            TaskViewRow::Text(format!("Task: {} {}", task.id, task.title)),
            TaskViewRow::Text(format!("Status: {}", task.status)),
            TaskViewRow::Text(format!("Task file: {}", task.path.display())),
        ],
        sections: vec![
            project_single_value_section("Description", &task.description),
            project_string_list_section("Planned work", &task.planned_work),
            project_string_list_section("Context refs", &task.context.refs),
            project_string_list_section("Context guidance", &task.context.guidance),
            project_jj_binding_section(task),
            project_task_counts_section(task.do_history.len(), task.archived_tries.len()),
        ],
    };

    if !task.parent_task.is_empty() {
        projected.intro.push(TaskViewRow::Text(format!(
            "Parent task: {}",
            task.parent_task
        )));
    }
    if !task.depends_on.is_empty() {
        projected.intro.push(TaskViewRow::Text(format!(
            "Depends on: {}",
            task.depends_on.join(", ")
        )));
    }
    if let Some(section) = project_latest_do_checkpoint_section(task) {
        projected.sections.push(section);
    }
    projected
        .sections
        .push(project_acceptance_contract_section(task));
    projected.sections.push(project_task_list_section(
        "Live subtasks",
        &view.live_descendants,
    ));
    if !view.rolled_up_descendants.is_empty() {
        projected.sections.push(project_task_list_section(
            "Rolled-up descendants",
            &view.rolled_up_descendants,
        ));
    }
    projected
}

fn project_task_list_section(
    heading: &'static str,
    tasks: &[crate::task_view::TaskListEntry],
) -> TaskViewSection {
    TaskViewSection {
        heading,
        rows: if tasks.is_empty() {
            vec![TaskViewRow::Bullet("(none)".to_string())]
        } else {
            tasks
                .iter()
                .map(|task| {
                    TaskViewRow::Bullet(format!("{} {} ({})", task.id, task.title, task.status))
                })
                .collect()
        },
    }
}

fn project_current_execution_section(state: &crate::model::LocalRuntimeState) -> TaskViewSection {
    let label = match state.mode {
        LocalMode::Do => format!("do:{}", state.node_id),
        LocalMode::Try => format!("try:{}", state.node_id),
    };
    let mut line = format!(
        "{} {}",
        label,
        if state.description.is_empty() {
            "(none)"
        } else {
            &state.description
        }
    );
    if state.mode == LocalMode::Try && !state.parent_node_id.is_empty() {
        line.push_str(&format!(" parent={}", state.parent_node_id));
    }
    TaskViewSection {
        heading: "Current execution node",
        rows: vec![TaskViewRow::Bullet(line)],
    }
}

fn project_do_history_section(task: &crate::model::TaskFile) -> TaskViewSection {
    TaskViewSection {
        heading: "Mainline do history",
        rows: if task.do_history.is_empty() {
            vec![TaskViewRow::Bullet("(none)".to_string())]
        } else {
            task.do_history
                .iter()
                .map(|checkpoint| {
                    TaskViewRow::Bullet(format!(
                        "do:{} {}",
                        checkpoint.id,
                        if checkpoint.description.is_empty() {
                            "(none)"
                        } else {
                            &checkpoint.description
                        }
                    ))
                })
                .collect()
        },
    }
}

fn project_archived_tries_section(task: &crate::model::TaskFile) -> TaskViewSection {
    TaskViewSection {
        heading: "Archived tries",
        rows: if task.archived_tries.is_empty() {
            vec![TaskViewRow::Bullet("(none)".to_string())]
        } else {
            task.archived_tries
                .iter()
                .map(|archived| {
                    let mut line = format!(
                        "try:{} {}",
                        archived.id,
                        if archived.description.is_empty() {
                            "(none)"
                        } else {
                            &archived.description
                        }
                    );
                    if !archived.parent_node_id.is_empty() {
                        line.push_str(&format!(" parent={}", archived.parent_node_id));
                    }
                    TaskViewRow::Bullet(line)
                })
                .collect()
        },
    }
}

fn project_redoable_undone_do_section(task: &crate::model::TaskFile) -> Option<TaskViewSection> {
    if task.redoable_undone_do.id.is_empty() {
        return None;
    }
    Some(TaskViewSection {
        heading: "Redoable undone do",
        rows: vec![TaskViewRow::Bullet(format!(
            "do:{} {}",
            task.redoable_undone_do.id,
            if task.redoable_undone_do.description.is_empty() {
                "(none)"
            } else {
                &task.redoable_undone_do.description
            }
        ))],
    })
}

fn project_acceptance_summary_section(task: &crate::model::TaskFile) -> TaskViewSection {
    let mut passed = 0usize;
    let mut pending = 0usize;
    let mut failed = 0usize;
    for item in &task.acceptance {
        match item.status {
            AcceptanceStatus::Passed => passed += 1,
            AcceptanceStatus::Failed => failed += 1,
            _ => pending += 1,
        }
    }
    TaskViewSection {
        heading: "Acceptance contract summary",
        rows: vec![
            TaskViewRow::Bullet(format!("passed: {passed}")),
            TaskViewRow::Bullet(format!("pending: {pending}")),
            TaskViewRow::Bullet(format!("failed: {failed}")),
        ],
    }
}

fn project_open_acceptance_items_section(task: &crate::model::TaskFile) -> Option<TaskViewSection> {
    let rows: Vec<_> = task
        .acceptance
        .iter()
        .filter(|item| item.status != AcceptanceStatus::Passed)
        .map(|item| {
            TaskViewRow::Bullet(format!(
                "[{}] {}: {} ({})",
                item.kind(),
                item.id,
                item.description,
                item.status
            ))
        })
        .collect();
    if rows.is_empty() {
        None
    } else {
        Some(TaskViewSection {
            heading: "Open acceptance-contract items",
            rows,
        })
    }
}

fn project_jj_binding_section(task: &crate::model::TaskFile) -> TaskViewSection {
    TaskViewSection {
        heading: "JJ binding",
        rows: vec![
            TaskViewRow::Bullet(format!(
                "workspace: {}",
                if task.jj.workspace.is_empty() {
                    "(unset)"
                } else {
                    &task.jj.workspace
                }
            )),
            TaskViewRow::Bullet(format!(
                "change_id: {}",
                if task.jj.change_id.is_empty() {
                    "(unset)"
                } else {
                    &task.jj.change_id
                }
            )),
        ],
    }
}

fn project_single_value_section(heading: &'static str, value: &str) -> TaskViewSection {
    TaskViewSection {
        heading,
        rows: vec![TaskViewRow::Bullet(if value.is_empty() {
            "(none)".to_string()
        } else {
            value.to_string()
        })],
    }
}

fn project_string_list_section(heading: &'static str, values: &[String]) -> TaskViewSection {
    TaskViewSection {
        heading,
        rows: if values.is_empty() {
            vec![TaskViewRow::Bullet("(none)".to_string())]
        } else {
            values.iter().cloned().map(TaskViewRow::Bullet).collect()
        },
    }
}

fn project_task_counts_section(do_count: usize, archived_try_count: usize) -> TaskViewSection {
    TaskViewSection {
        heading: "Execution history",
        rows: vec![
            TaskViewRow::KeyValue("Do checkpoints", do_count.to_string()),
            TaskViewRow::KeyValue("Archived tries", archived_try_count.to_string()),
        ],
    }
}

fn project_latest_do_checkpoint_section(task: &crate::model::TaskFile) -> Option<TaskViewSection> {
    let last = task.do_history.last()?;
    Some(TaskViewSection {
        heading: "Latest do checkpoint",
        rows: vec![
            TaskViewRow::Bullet(format!(
                "description: {}",
                if last.description.is_empty() {
                    "(none)"
                } else {
                    &last.description
                }
            )),
            TaskViewRow::Bullet(format!(
                "workspace: {}",
                if last.workspace.is_empty() {
                    "(unset)"
                } else {
                    &last.workspace
                }
            )),
            TaskViewRow::Bullet(format!(
                "change_id: {}",
                if last.change_id.is_empty() {
                    "(unset)"
                } else {
                    &last.change_id
                }
            )),
            TaskViewRow::Bullet(format!(
                "recorded_at: {}",
                if last.recorded_at.is_empty() {
                    "(unset)"
                } else {
                    &last.recorded_at
                }
            )),
        ],
    })
}

fn project_acceptance_contract_section(task: &crate::model::TaskFile) -> TaskViewSection {
    TaskViewSection {
        heading: "Acceptance contract",
        rows: if task.acceptance.is_empty() {
            vec![TaskViewRow::Bullet("(none)".to_string())]
        } else {
            task.acceptance
                .iter()
                .map(|item| {
                    let mut detail = String::new();
                    if !item.command.is_empty() {
                        detail = format!(" command={}", item.command);
                    } else if !item.reviewer_profile.is_empty() {
                        detail = format!(" reviewer={}", item.reviewer_profile);
                    }
                    TaskViewRow::Bullet(format!(
                        "[{}] {}: {}{} status={}",
                        item.kind(),
                        item.id,
                        item.description,
                        detail,
                        item.status
                    ))
                })
                .collect()
        },
    }
}
