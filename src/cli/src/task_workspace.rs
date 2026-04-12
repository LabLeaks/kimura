use std::path::{Path, PathBuf};

use crate::error::{KimuraError, Result, TaskStateError};
use crate::lease::write_active_task_workspace_lease;
use crate::model::{KimuraConfig, TaskFile, TaskPauseResult, TaskStartResult};
use crate::task_runtime::{
    auto_pause_prior_active_lease_if_needed, clear_task_runtime_bindings_except,
    force_pause_task_with_recovery, pause_task_internal,
};
use crate::task_store::{
    find_task_path_by_id, load_task, parse_task_file, resolve_task_path, write_task_file,
};
use crate::vcs::{current_jj_change_id_in, jj_workspace_add};
use crate::wire::WorkspaceStateDto;
use crate::workspace::{
    clear_workspace_permission_friction, current_workspace_root, list_workspaces,
    read_workspace_state, workspace_root_for, workspace_state_path, write_workspace_state,
    write_workspace_task_id,
};

pub(crate) fn default_task_workspace_name(task_id: &str) -> String {
    format!("task-{task_id}")
}

fn managed_workspace_root_dir(repo_root: &Path) -> PathBuf {
    let repo_name = repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repo");
    repo_root
        .parent()
        .unwrap_or(repo_root)
        .join(format!(".{repo_name}-kimura-workspaces"))
}

pub(crate) fn managed_workspace_path(repo_root: &Path, task_id: &str) -> PathBuf {
    managed_workspace_root_dir(repo_root).join(default_task_workspace_name(task_id))
}

fn ensure_task_workspace_home(
    repo_root: &Path,
    task: &TaskFile,
    current_workspace_name: &str,
) -> Result<(String, PathBuf)> {
    let workspaces = list_workspaces();
    if !task.jj.workspace.trim().is_empty() {
        if let Some(existing) = workspaces
            .iter()
            .find(|workspace| workspace.name == task.jj.workspace)
        {
            return Ok((existing.name.clone(), existing.root.clone()));
        }
    }

    let current_workspace_root = current_workspace_root();
    if current_workspace_root.as_deref() == Some(repo_root) {
        return Ok((current_workspace_name.to_string(), repo_root.to_path_buf()));
    }

    let workspace_name = if task.jj.workspace.trim().is_empty() {
        default_task_workspace_name(&task.id)
    } else {
        task.jj.workspace.clone()
    };
    let workspace_path = managed_workspace_path(repo_root, &task.id);
    if !workspaces
        .iter()
        .any(|workspace| workspace.name == workspace_name)
    {
        jj_workspace_add(repo_root, &workspace_path, &workspace_name)?;
    }
    Ok((workspace_name, workspace_path))
}

fn ensure_managed_task_workspace_home(
    repo_root: &Path,
    task: &TaskFile,
) -> Result<(String, PathBuf)> {
    let workspaces = list_workspaces();
    if !task.jj.workspace.trim().is_empty() {
        if let Some(existing) = workspaces
            .iter()
            .find(|workspace| workspace.name == task.jj.workspace)
        {
            return Ok((existing.name.clone(), existing.root.clone()));
        }
    }

    let workspace_name = if task.jj.workspace.trim().is_empty() {
        default_task_workspace_name(&task.id)
    } else {
        task.jj.workspace.clone()
    };
    let workspace_path = managed_workspace_path(repo_root, &task.id);
    if !workspaces
        .iter()
        .any(|workspace| workspace.name == workspace_name)
    {
        jj_workspace_add(repo_root, &workspace_path, &workspace_name)?;
    }
    Ok((workspace_name, workspace_path))
}

pub(crate) fn start_task(
    repo_root: &Path,
    config: &KimuraConfig,
    workspace_name: &str,
    task_id: &str,
) -> Result<TaskStartResult> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let task_path = find_task_path_by_id(&tasks_dir, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let (target_workspace_name, target_workspace_root) =
        ensure_task_workspace_home(repo_root, &task, workspace_name)?;
    auto_pause_prior_active_lease_if_needed(
        repo_root,
        &target_workspace_name,
        &target_workspace_root,
        &task.id,
    )?;
    let workspace_state_path = workspace_state_path(repo_root, &target_workspace_name);
    let workspace_state = read_workspace_state(&workspace_state_path);
    let allows_rebinding_current_workspace = workspace_state.paused
        && !workspace_state.task_id.is_empty()
        && workspace_state.task_id != task.id
        && target_workspace_name == workspace_name;
    if workspace_state.paused && workspace_state.task_id == task.id {
        return Err(TaskStateError::TaskPausedRequiresResume {
            task_id: task.id.clone(),
            workspace: target_workspace_name,
        }
        .into());
    }
    if workspace_state.paused
        && !workspace_state.task_id.is_empty()
        && workspace_state.task_id != task.id
        && !allows_rebinding_current_workspace
    {
        return Err(TaskStateError::WorkspacePausedForAnotherTask {
            workspace: target_workspace_name.clone(),
            task_id: workspace_state.task_id,
        }
        .into());
    }
    clear_task_runtime_bindings_except(repo_root, &task.id, Some(&target_workspace_name))?;
    clear_workspace_permission_friction(repo_root, &target_workspace_root)?;
    task.jj.workspace = target_workspace_name.clone();
    task.jj.change_id = current_jj_change_id_in(&target_workspace_root)?;
    write_task_file(&task)?;
    write_workspace_task_id(&workspace_state_path, task_id)?;
    let session_credential_path = crate::lease::create_task_session_credential(
        repo_root,
        &target_workspace_name,
        &target_workspace_root,
        task_id,
    )?;
    write_active_task_workspace_lease(
        repo_root,
        &target_workspace_name,
        &target_workspace_root,
        task_id,
    )?;
    Ok(TaskStartResult {
        task,
        workspace_root: target_workspace_root,
        session_credential_path,
    })
}

pub(crate) fn ensure_task_home_binding(repo_root: &Path, task_id: &str) -> Result<TaskFile> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let (target_workspace_name, target_workspace_root) =
        ensure_managed_task_workspace_home(repo_root, &task)?;
    clear_task_runtime_bindings_except(repo_root, &task.id, Some(&target_workspace_name))?;
    task.jj.workspace = target_workspace_name.clone();
    task.jj.change_id = current_jj_change_id_in(&target_workspace_root)?;
    write_task_file(&task)?;
    write_workspace_task_id(
        &workspace_state_path(repo_root, &target_workspace_name),
        task_id,
    )?;
    Ok(task)
}

pub(crate) fn sync_task_jj_binding(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
) -> Result<TaskFile> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    task.jj.workspace = workspace_name.to_string();
    task.jj.change_id = current_jj_change_id_in(&workspace_root)?;
    write_task_file(&task)?;
    Ok(task)
}

pub(crate) fn active_task(repo_root: &Path, workspace_name: &str) -> Result<Option<TaskFile>> {
    let workspace_state = read_workspace_state(&workspace_state_path(repo_root, workspace_name));
    if workspace_state.paused {
        return Ok(None);
    }
    let active_task_id = workspace_state.task_id;
    if active_task_id.is_empty() {
        return Ok(None);
    }

    let task_path = resolve_task_path(repo_root, &active_task_id).map_err(|error| match error {
        KimuraError::TaskState(TaskStateError::NotFound { .. }) => {
            TaskStateError::WorkspaceTaskFileMissing {
                task_id: active_task_id.clone(),
            }
            .into()
        }
        other => other,
    })?;
    parse_task_file(&task_path).map(Some)
}

pub(crate) fn paused_task(repo_root: &Path, workspace_name: &str) -> Result<Option<TaskFile>> {
    let workspace_state = read_workspace_state(&workspace_state_path(repo_root, workspace_name));
    if !workspace_state.paused || workspace_state.task_id.is_empty() {
        return Ok(None);
    }

    let task_path =
        resolve_task_path(repo_root, &workspace_state.task_id).map_err(|error| match error {
            KimuraError::TaskState(TaskStateError::NotFound { .. }) => {
                TaskStateError::WorkspaceTaskFileMissing {
                    task_id: workspace_state.task_id.clone(),
                }
                .into()
            }
            other => other,
        })?;
    parse_task_file(&task_path).map(Some)
}

pub(crate) fn pause_task(repo_root: &Path, task_id: &str, force: bool) -> Result<TaskPauseResult> {
    let mut task = load_task(repo_root, task_id)?;
    match pause_task_internal(repo_root, &mut task) {
        Ok(result) => Ok(result),
        Err(
            KimuraError::TaskState(TaskStateError::PauseWhileLocalExecutionActive { .. })
            | KimuraError::TaskState(TaskStateError::MissingSessionCredential { .. })
            | KimuraError::TaskState(TaskStateError::SessionCredentialMismatch { .. })
            | KimuraError::TaskState(TaskStateError::InvalidLeaseSignature { .. }),
        ) if force => force_pause_task_with_recovery(repo_root, &mut task),
        Err(error) => Err(error),
    }
}

pub(crate) fn resume_task(repo_root: &Path, task_id: &str) -> Result<TaskStartResult> {
    let mut task = load_task(repo_root, task_id)?;
    if task.jj.workspace.trim().is_empty() {
        return Err(TaskStateError::TaskNotPaused { task_id: task.id }.into());
    }
    let workspace_name = task.jj.workspace.clone();
    let workspace_root = workspace_root_for(repo_root, &workspace_name)?;
    auto_pause_prior_active_lease_if_needed(repo_root, &workspace_name, &workspace_root, &task.id)?;
    clear_task_runtime_bindings_except(repo_root, &task.id, Some(&workspace_name))?;
    let state_path = workspace_state_path(repo_root, &workspace_name);
    let workspace_state = read_workspace_state(&state_path);
    if !workspace_state.paused || workspace_state.task_id != task.id {
        return Err(TaskStateError::TaskNotPaused { task_id: task.id }.into());
    }
    clear_workspace_permission_friction(repo_root, &workspace_root)?;
    write_workspace_state(
        &state_path,
        &WorkspaceStateDto {
            task_id: task.id.clone(),
            paused: false,
        },
    )?;
    task.jj.change_id = current_jj_change_id_in(&workspace_root)?;
    write_task_file(&task)?;
    let session_credential_path = crate::lease::create_task_session_credential(
        repo_root,
        &workspace_name,
        &workspace_root,
        &task.id,
    )?;
    write_active_task_workspace_lease(repo_root, &workspace_name, &workspace_root, &task.id)?;
    Ok(TaskStartResult {
        task,
        workspace_root,
        session_credential_path,
    })
}
