/**
@module KIMURA.DOMAIN.TASK_STATUS
Promotes open tasks out of the untouched planned state once they accumulate durable progress, while leaving closed outcomes explicit.
*/
// @fileimplements KIMURA.DOMAIN.TASK_STATUS
use std::path::Path;

use crate::error::Result;
use crate::model::{AcceptanceStatus, TaskFile, TaskStatus};
use crate::task_graph::{load_descendant_tasks, load_rolled_up_descendant_tasks};

fn has_redoable_undone_do(task: &TaskFile) -> bool {
    !task.redoable_undone_do.id.trim().is_empty()
        || !task.redoable_undone_do.description.trim().is_empty()
        || !task.redoable_undone_do.workspace.trim().is_empty()
        || !task.redoable_undone_do.origin_commit_id.trim().is_empty()
        || !task.redoable_undone_do.change_id.trim().is_empty()
        || !task.redoable_undone_do.commit_id.trim().is_empty()
        || !task.redoable_undone_do.cleared_at.trim().is_empty()
}

fn has_closeout_progress(task: &TaskFile) -> bool {
    !task.closeout.accepted_at.trim().is_empty()
        || !task.closeout.archived_at.trim().is_empty()
        || !task.closeout.rolled_up_at.trim().is_empty()
        || !task.closeout.rollup_id.trim().is_empty()
        || !task.closeout.canceled_at.trim().is_empty()
        || task.closeout.landed
        || !task.closeout.notes.trim().is_empty()
}

fn has_direct_durable_progress(task: &TaskFile) -> bool {
    task.has_forks
        || !task.jj.change_id.trim().is_empty()
        || !task.jj.workspace.trim().is_empty()
        || !task.do_history.is_empty()
        || has_redoable_undone_do(task)
        || !task.archived_tries.is_empty()
        || !task.check.digest.trim().is_empty()
        || !task.check.checked_at.trim().is_empty()
        || has_closeout_progress(task)
        || task
            .acceptance
            .iter()
            .any(|item| item.status != AcceptanceStatus::Pending)
}

pub(crate) fn promote_planned_task_from_direct_progress(task: &mut TaskFile) -> bool {
    if task.status == TaskStatus::Planned && has_direct_durable_progress(task) {
        task.status = TaskStatus::Active;
        return true;
    }
    false
}

pub(crate) fn promote_planned_task_if_active(
    repo_root: &Path,
    task: &mut TaskFile,
) -> Result<bool> {
    if promote_planned_task_from_direct_progress(task) {
        return Ok(true);
    }
    if task.status != TaskStatus::Planned {
        return Ok(false);
    }

    let has_descendant_progress = !load_descendant_tasks(repo_root, &task.id)?.is_empty()
        || !load_rolled_up_descendant_tasks(repo_root, &task.id)?.is_empty();

    if has_descendant_progress {
        task.status = TaskStatus::Active;
        return Ok(true);
    }

    Ok(false)
}
