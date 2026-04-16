/**
@module KIMURA.DOMAIN.TASK_HISTORY
Stores the user-visible execution narrative of a task—mainline `do` checkpoints, archived `try` branches, and the one redo slot—using snapshots supplied by runtime transitions instead of looking up live policy state itself.
*/
// @fileimplements KIMURA.DOMAIN.TASK_HISTORY
use std::path::Path;

use chrono::Utc;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::{ArchivedTryState, DoCheckpoint, RedoableUndoneDoState, TryArchiveResult};
use crate::task_store::{load_task, parse_task_file, resolve_task_path, write_task_file};

#[derive(Debug, Clone)]
pub struct ArchivedTryAppendInput {
    pub task_id: String,
    pub try_id: String,
    pub parent_node_id: String,
    pub workspace: String,
    pub description: String,
    pub origin_commit_id: String,
    pub change_id: String,
    pub commit_id: String,
}

pub fn append_do_checkpoint(
    repo_root: &Path,
    do_id: &str,
    workspace_name: &str,
    task_id: &str,
    description: &str,
    change_id: &str,
) -> Result<DoCheckpoint> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    task.jj.workspace = workspace_name.to_string();
    task.jj.change_id = change_id.to_string();
    let checkpoint = DoCheckpoint {
        id: do_id.to_string(),
        description: description.trim().to_string(),
        workspace: workspace_name.to_string(),
        change_id: change_id.to_string(),
        recorded_at: Utc::now().to_rfc3339(),
    };
    task.do_history.push(checkpoint.clone());
    write_task_file(&task)?;
    Ok(checkpoint)
}

fn parse_history_id(id: &str, context: &str) -> Result<usize> {
    let parsed = id.parse::<usize>().map_err(|_| {
        KimuraError::ConfigShape(format!(
            "{context} must be a positive integer string, found `{id}`"
        ))
    })?;
    if parsed == 0 {
        return Err(KimuraError::ConfigShape(format!(
            "{context} must be a positive integer string, found `{id}`"
        )));
    }
    Ok(parsed)
}

fn next_archived_try_id(task: &crate::model::TaskFile) -> Result<String> {
    let highest = task
        .archived_tries
        .iter()
        .try_fold(0usize, |highest, item| {
            Ok::<usize, KimuraError>(highest.max(parse_history_id(&item.id, "archived try id")?))
        })?;
    Ok((highest + 1).to_string())
}

fn next_do_checkpoint_id(task: &crate::model::TaskFile) -> Result<String> {
    let highest = task.do_history.iter().try_fold(0usize, |highest, item| {
        Ok::<usize, KimuraError>(highest.max(parse_history_id(&item.id, "do checkpoint id")?))
    })?;
    let highest = if task.redoable_undone_do.id.is_empty() {
        highest
    } else {
        highest.max(parse_history_id(
            &task.redoable_undone_do.id,
            "redoable undone do id",
        )?)
    };
    Ok((highest + 1).to_string())
}

pub fn clear_redoable_undone_do(repo_root: &Path, task_id: &str) -> Result<()> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    task.redoable_undone_do = RedoableUndoneDoState::default();
    write_task_file(&task)
}

pub fn store_redoable_undone_do(
    repo_root: &Path,
    task_id: &str,
    redoable: RedoableUndoneDoState,
) -> Result<()> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    task.redoable_undone_do = redoable;
    write_task_file(&task)
}

pub fn load_redoable_undone_do(repo_root: &Path, task_id: &str) -> Result<RedoableUndoneDoState> {
    let task = load_task(repo_root, task_id)?;
    Ok(task.redoable_undone_do)
}

pub fn append_archived_try(
    repo_root: &Path,
    input: &ArchivedTryAppendInput,
) -> Result<TryArchiveResult> {
    let task_path = resolve_task_path(repo_root, &input.task_id)?;
    let mut task = parse_task_file(&task_path)?;
    task.archived_tries.push(ArchivedTryState {
        id: input.try_id.clone(),
        parent_node_id: input.parent_node_id.clone(),
        task_id: task.id.clone(),
        workspace: input.workspace.clone(),
        description: input.description.trim().to_string(),
        origin_commit_id: input.origin_commit_id.clone(),
        created_at: Utc::now().to_rfc3339(),
        change_id: input.change_id.clone(),
        commit_id: input.commit_id.clone(),
    });
    write_task_file(&task)?;
    Ok(TryArchiveResult {
        try_id: input.try_id.clone(),
        change_id: input.change_id.clone(),
        commit_id: input.commit_id.clone(),
    })
}

pub fn next_try_id(repo_root: &Path, task_id: &str) -> Result<String> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let task = parse_task_file(&task_path)?;
    next_archived_try_id(&task)
}

pub fn next_do_id(repo_root: &Path, task_id: &str) -> Result<String> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let task = parse_task_file(&task_path)?;
    next_do_checkpoint_id(&task)
}

pub fn load_archived_try_for_task(
    repo_root: &Path,
    task_id: &str,
    try_id: &str,
) -> Result<ArchivedTryState> {
    let task = load_task(repo_root, task_id)?;
    task.archived_tries
        .into_iter()
        .find(|item| item.id == try_id)
        .ok_or_else(|| {
            TaskStateError::ArchivedTryNotFound {
                try_id: try_id.to_string(),
            }
            .into()
        })
}
