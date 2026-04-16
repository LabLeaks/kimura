/**
@module KIMURA.RUNTIME.LOCAL_EXECUTION
Forces JJ-visible deliverable work through explicit, intent-bearing local execution envelopes so leased task work is writable only during active `do` or `try` and remains recoverable as mainline or archived branch history.
*/
// @fileimplements KIMURA.RUNTIME.LOCAL_EXECUTION
use std::path::Path;

use chrono::Utc;

use crate::error::{Result, TaskStateError};
use crate::local::{
    clear_local_state, ensure_local_runtime_dir, inspect_local_state, local_state_path,
    write_local_state,
};
use crate::model::{
    LocalExecutionHeader, LocalMode, LocalRuntimeState, LocalStatusResult, TaskStatus,
};
use crate::task_store::load_task;
use crate::workspace_lifecycle::sync_task_jj_binding;

pub(crate) fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

pub(crate) fn ensure_task_open_for_local_execution(repo_root: &Path, task_id: &str) -> Result<()> {
    let task = load_task(repo_root, task_id)?;
    if task.status == TaskStatus::Accepted {
        return Err(TaskStateError::TaskAcceptedForExecution { task_id: task.id }.into());
    }
    Ok(())
}

pub(crate) fn build_local_execution_header(
    repo_root: &Path,
    task_id: &str,
    mode: LocalMode,
    local_intent: &str,
) -> Result<LocalExecutionHeader> {
    let task = load_task(repo_root, task_id)?;
    Ok(LocalExecutionHeader {
        task_id: task.id,
        task_title: task.title,
        workspace: task.jj.workspace,
        task_change_id: task.jj.change_id,
        mode,
        local_intent: local_intent.trim().to_string(),
    })
}

pub(crate) fn start_do_state(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    node_id: &str,
    description: &str,
    origin_commit_id: &str,
) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name)?;
    let state = LocalRuntimeState {
        workspace: workspace_name.to_string(),
        task_id: task_id.to_string(),
        mode: LocalMode::Do,
        node_id: node_id.to_string(),
        parent_node_id: String::new(),
        description: description.trim().to_string(),
        started_at: now_rfc3339(),
        origin_commit_id: origin_commit_id.to_string(),
    };
    write_local_state(&state_path, &state)?;
    sync_task_jj_binding(repo_root, workspace_name, task_id)?;
    inspect_local_state(repo_root, workspace_name)
}

pub(crate) fn start_try_state(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    node_id: &str,
    parent_node_id: &str,
    description: &str,
    origin_commit_id: &str,
) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name)?;
    let state = LocalRuntimeState {
        workspace: workspace_name.to_string(),
        task_id: task_id.to_string(),
        mode: LocalMode::Try,
        node_id: node_id.to_string(),
        parent_node_id: parent_node_id.to_string(),
        description: description.trim().to_string(),
        started_at: now_rfc3339(),
        origin_commit_id: origin_commit_id.to_string(),
    };
    write_local_state(&state_path, &state)?;
    sync_task_jj_binding(repo_root, workspace_name, task_id)?;
    inspect_local_state(repo_root, workspace_name)
}

pub(crate) fn clear_local_runtime(
    repo_root: &Path,
    workspace_name: &str,
) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    clear_local_state(&local_state_path(repo_root, workspace_name)?)?;
    inspect_local_state(repo_root, workspace_name)
}
