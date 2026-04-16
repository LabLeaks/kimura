/**
@module KIMURA.RUNTIME.LOCAL_EXECUTION.CLOSEOUT
Closes, undoes, and redoes active local execution state while enforcing release authorization and redo checkpoint integrity.
*/
// @fileimplements KIMURA.RUNTIME.LOCAL_EXECUTION.CLOSEOUT
use std::path::Path;

use crate::error::{Result, TaskStateError};
use crate::execution_auth::{
    clear_execution_authorization, ensure_execution_authorization_release_allowed,
    inspect_execution_authorization,
};
use crate::local::inspect_local_state;
use crate::local_execution::{
    build_local_execution_header, clear_local_runtime, ensure_task_open_for_local_execution,
    start_do_state,
};
use crate::model::{
    DoCommandResult, DoneCommandResult, LocalMode, RedoableUndoneDoState, UndoCommandResult,
};
use crate::task_history::{
    append_do_checkpoint, clear_redoable_undone_do, load_redoable_undone_do,
    store_redoable_undone_do,
};
use crate::vcs::{
    current_jj_change_id_in, current_jj_commit_id_in, jj_edit_change, jj_new_change,
    jj_restore_from_revision,
};
use crate::workspace_discovery::workspace_root_for;
use crate::workspace_lifecycle::sync_task_jj_binding;
use crate::write_policy::active_task_id_for_writes;

fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}

pub fn execute_redo(repo_root: &Path, workspace_name: &str) -> Result<DoCommandResult> {
    let active_task_id = active_task_id_for_writes(repo_root, workspace_name)?;
    ensure_task_open_for_local_execution(repo_root, &active_task_id)?;
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let local = inspect_local_state(repo_root, workspace_name)?;
    if local.state.is_some() {
        return Err(TaskStateError::RedoWhileLocalExecutionActive {
            workspace: workspace_name.to_string(),
        }
        .into());
    }

    let redoable = load_redoable_undone_do(repo_root, &active_task_id)?;
    if redoable.id.trim().is_empty() {
        return Err(TaskStateError::NoRedoableUndoneDo {
            task_id: active_task_id,
        }
        .into());
    }
    crate::write_policy::ensure_workspace_write_authorization(
        repo_root,
        workspace_name,
        &active_task_id,
        &redoable.description,
        LocalMode::Do,
    )?;
    jj_edit_change(&workspace_root, &redoable.change_id)?;
    jj_restore_from_revision(&workspace_root, &redoable.commit_id)?;
    let local_status = start_do_state(
        repo_root,
        workspace_name,
        &active_task_id,
        &redoable.id,
        &redoable.description,
        &redoable.origin_commit_id,
    )?;
    clear_redoable_undone_do(repo_root, &active_task_id)?;
    let execution_header = build_local_execution_header(
        repo_root,
        &active_task_id,
        LocalMode::Do,
        &redoable.description,
    )?;
    Ok(DoCommandResult {
        message: "Redid undone do".to_string(),
        archived_try: None,
        execution_header,
        local_status,
    })
}

pub fn execute_undo(repo_root: &Path, workspace_name: &str) -> Result<UndoCommandResult> {
    let local = inspect_local_state(repo_root, workspace_name)?;
    let Some(state) = local.state else {
        return Err(TaskStateError::NoActiveLocalState {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    if state.mode == LocalMode::Try {
        return Err(TaskStateError::UndoWhileTryActive {
            workspace: workspace_name.to_string(),
        }
        .into());
    }
    ensure_task_open_for_local_execution(repo_root, &state.task_id)?;

    let authorization = inspect_execution_authorization(repo_root, workspace_name)?;
    let Some(_authorization) = authorization.authorization else {
        return Err(TaskStateError::NoActiveExecutionAuthorization {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    if !authorization.signature_valid || !authorization.writes_authorized {
        return Err(TaskStateError::InvalidLeaseSignature {
            workspace: workspace_name.to_string(),
        }
        .into());
    }

    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    ensure_execution_authorization_release_allowed(
        repo_root,
        workspace_name,
        &workspace_root,
        &state.task_id,
    )?;
    let undone_do = RedoableUndoneDoState {
        id: state.node_id.clone(),
        description: state.description.clone(),
        workspace: workspace_name.to_string(),
        origin_commit_id: state.origin_commit_id.clone(),
        change_id: current_jj_change_id_in(&workspace_root)?,
        commit_id: current_jj_commit_id_in(&workspace_root)?,
        cleared_at: now_rfc3339(),
    };
    store_redoable_undone_do(repo_root, &state.task_id, undone_do.clone())?;
    if !state.origin_commit_id.trim().is_empty() {
        jj_restore_from_revision(&workspace_root, &state.origin_commit_id)?;
    }
    sync_task_jj_binding(repo_root, workspace_name, &state.task_id)?;
    let local_status = clear_local_runtime(repo_root, workspace_name)?;
    let execution_authorization_status = clear_execution_authorization(repo_root, workspace_name)?;
    Ok(UndoCommandResult {
        undone_do,
        local_status,
        execution_authorization_status,
    })
}

pub fn execute_done(repo_root: &Path, workspace_name: &str) -> Result<DoneCommandResult> {
    let local = inspect_local_state(repo_root, workspace_name)?;
    let Some(state) = local.state else {
        return Err(TaskStateError::NoActiveLocalState {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    if state.mode == LocalMode::Try {
        return Err(TaskStateError::DoneWhileTryActive {
            workspace: workspace_name.to_string(),
        }
        .into());
    }
    ensure_task_open_for_local_execution(repo_root, &state.task_id)?;

    let authorization = inspect_execution_authorization(repo_root, workspace_name)?;
    let Some(_authorization) = authorization.authorization else {
        return Err(TaskStateError::NoActiveExecutionAuthorization {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    if !authorization.signature_valid || !authorization.writes_authorized {
        return Err(TaskStateError::InvalidLeaseSignature {
            workspace: workspace_name.to_string(),
        }
        .into());
    }

    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    ensure_execution_authorization_release_allowed(
        repo_root,
        workspace_name,
        &workspace_root,
        &state.task_id,
    )?;
    let checkpoint = append_do_checkpoint(
        repo_root,
        &state.node_id,
        workspace_name,
        &state.task_id,
        &state.description,
        &current_jj_change_id_in(&workspace_root)?,
    )?;
    jj_new_change(&workspace_root, "@", None)?;
    sync_task_jj_binding(repo_root, workspace_name, &state.task_id)?;
    let local_status = clear_local_runtime(repo_root, workspace_name)?;
    let execution_authorization_status = clear_execution_authorization(repo_root, workspace_name)?;
    Ok(DoneCommandResult {
        checkpoint,
        local_status,
        execution_authorization_status,
    })
}
