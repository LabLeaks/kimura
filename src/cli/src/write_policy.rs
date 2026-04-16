/**
@module KIMURA.RUNTIME.WRITE_POLICY
Owns the runtime decision for when JJ-visible task-workspace writes are currently allowed so local execution and watcher reconciliation do not restitch the same rule from separate lower-level helpers.
*/
// @fileimplements KIMURA.RUNTIME.WRITE_POLICY
use std::path::Path;

use crate::error::{Result, TaskStateError};
use crate::execution_auth::{
    acquire_execution_authorization, execution_authorization_path,
    execution_authorization_signature_valid, load_execution_authorization,
};
use crate::model::{ExecutionAuthorizationStatusResult, LocalMode};
use crate::workspace::{read_workspace_state, workspace_state_path};
use crate::workspace_discovery::workspace_root_for;

#[derive(Debug, Clone)]
pub struct WorkspaceWritePolicyStatus {
    pub authorization_status: ExecutionAuthorizationStatusResult,
}

pub fn active_task_id_for_writes(repo_root: &Path, workspace_name: &str) -> Result<String> {
    let workspace_state = read_workspace_state(&workspace_state_path(repo_root, workspace_name))?;
    if workspace_state.paused || workspace_state.task_id.is_empty() {
        return Err(TaskStateError::WorkspaceHasNoActiveTask {
            workspace: workspace_name.to_string(),
        }
        .into());
    }
    Ok(workspace_state.task_id)
}

pub fn inspect_workspace_write_policy(
    repo_root: &Path,
    workspace_name: &str,
) -> Result<WorkspaceWritePolicyStatus> {
    let active_task_id = match active_task_id_for_writes(repo_root, workspace_name) {
        Ok(task_id) => Some(task_id),
        Err(crate::error::KimuraError::TaskState(TaskStateError::WorkspaceHasNoActiveTask {
            ..
        })) => None,
        Err(error) => return Err(error),
    };
    let authorization =
        load_execution_authorization(&execution_authorization_path(repo_root, workspace_name)?)?;
    let signature_valid = match authorization.as_ref() {
        Some(state) => execution_authorization_signature_valid(state)?,
        None => false,
    };
    let writes_authorized = active_task_id
        .as_ref()
        .zip(authorization.as_ref())
        .map(|(task_id, state)| {
            crate::execution_auth::writes_are_authorized(
                repo_root,
                workspace_name,
                Some(state),
                task_id,
            )
        })
        .unwrap_or(false);
    let authorization_status = ExecutionAuthorizationStatusResult {
        workspace: workspace_name.to_string(),
        authorization_path: execution_authorization_path(repo_root, workspace_name)?,
        active_task_id: active_task_id.unwrap_or_default(),
        writes_authorized,
        signature_valid,
        authorization,
    };
    Ok(WorkspaceWritePolicyStatus {
        authorization_status,
    })
}

pub fn ensure_workspace_write_authorization(
    repo_root: &Path,
    workspace_name: &str,
    active_task_id: &str,
    description: &str,
    mode: LocalMode,
) -> Result<ExecutionAuthorizationStatusResult> {
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let existing = inspect_workspace_write_policy(repo_root, workspace_name)?;
    match existing.authorization_status.authorization.as_ref() {
        Some(authorization)
            if authorization.task_id == active_task_id
                && existing.authorization_status.signature_valid
                && existing.authorization_status.writes_authorized =>
        {
            Ok(existing.authorization_status)
        }
        Some(authorization) if authorization.task_id == active_task_id => {
            Err(TaskStateError::InvalidLeaseSignature {
                workspace: workspace_name.to_string(),
            }
            .into())
        }
        Some(_) => Err(TaskStateError::ExecutionAuthorizationAlreadyActive {
            workspace: workspace_name.to_string(),
        }
        .into()),
        None => acquire_execution_authorization(
            repo_root,
            workspace_name,
            &workspace_root,
            active_task_id,
            description,
            mode,
        ),
    }
}
