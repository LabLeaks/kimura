/**
@module KIMURA.RUNTIME.LOCAL_EXECUTION.TRY_ARCHIVE
Captures, persists, reloads, and re-promotes archived local try states for task workspaces.
*/
// @fileimplements KIMURA.RUNTIME.LOCAL_EXECUTION.TRY_ARCHIVE
use std::path::Path;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::{ArchivedTryState, LocalMode, LocalRuntimeState, TryArchiveResult};
use crate::task_history::{
    append_archived_try, load_archived_try_for_task, ArchivedTryAppendInput,
};
use crate::vcs::{
    current_jj_change_id_in, current_jj_commit_id_in, jj_duplicate_change, jj_edit_change,
    jj_restore_from_revision,
};
use crate::workspace_discovery::workspace_root_for;

#[derive(Debug, Clone)]
pub(crate) struct PendingArchivedTry {
    pub id: String,
    pub parent_node_id: String,
    pub task_id: String,
    pub workspace: String,
    pub description: String,
    pub origin_commit_id: String,
    pub change_id: String,
    pub commit_id: String,
}

pub(crate) fn capture_active_try(
    repo_root: &Path,
    state: &LocalRuntimeState,
) -> Result<PendingArchivedTry> {
    if state.mode != LocalMode::Try {
        return Err(TaskStateError::NoActiveTry {
            workspace: state.workspace.clone(),
        }
        .into());
    }

    let workspace_root = workspace_root_for(repo_root, &state.workspace)?;
    let change_id = current_jj_change_id_in(&workspace_root)?;
    let commit_id = current_jj_commit_id_in(&workspace_root)?;
    Ok(PendingArchivedTry {
        id: state.node_id.clone(),
        parent_node_id: state.parent_node_id.clone(),
        task_id: state.task_id.clone(),
        workspace: state.workspace.clone(),
        description: state.description.clone(),
        origin_commit_id: state.origin_commit_id.clone(),
        change_id,
        commit_id,
    })
}

pub(crate) fn persist_archived_try(
    repo_root: &Path,
    archived: &PendingArchivedTry,
) -> Result<TryArchiveResult> {
    append_archived_try(
        repo_root,
        &ArchivedTryAppendInput {
            task_id: archived.task_id.clone(),
            try_id: archived.id.clone(),
            parent_node_id: archived.parent_node_id.clone(),
            workspace: archived.workspace.clone(),
            description: archived.description.clone(),
            origin_commit_id: archived.origin_commit_id.clone(),
            change_id: archived.change_id.clone(),
            commit_id: archived.commit_id.clone(),
        },
    )
}

pub(crate) fn load_archived_try(
    repo_root: &Path,
    task_id: &str,
    try_id: &str,
) -> Result<ArchivedTryState> {
    load_archived_try_for_task(repo_root, task_id, try_id)
}

pub(crate) fn ensure_archived_try_matches_active_task(
    archived: &ArchivedTryState,
    active_task_id: &str,
) -> Result<()> {
    if archived.task_id != active_task_id {
        return Err(TaskStateError::ArchivedTryWrongTask {
            try_id: archived.id.clone(),
            task_id: archived.task_id.clone(),
            active_task_id: active_task_id.to_string(),
        }
        .into());
    }
    Ok(())
}

pub(crate) fn promote_archived_try(
    repo_root: &Path,
    workspace_name: &str,
    archived: &ArchivedTryState,
) -> Result<()> {
    if archived.commit_id.trim().is_empty() {
        return Err(KimuraError::ConfigShape(format!(
            "archived try {} is missing native jj commit metadata",
            archived.id
        )));
    }
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let duplicated_change_id = jj_duplicate_change(&workspace_root, &archived.commit_id)?;
    jj_edit_change(&workspace_root, &duplicated_change_id)?;
    jj_restore_from_revision(&workspace_root, &duplicated_change_id)
}
