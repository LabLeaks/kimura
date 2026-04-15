use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::Serialize;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::execution_auth::{
    create_task_session_credential, ensure_recovery_key_from_stdin,
    force_revoke_task_workspace_authority, release_execution_authorization,
};
use crate::lease_registry::{
    clear_active_task_workspace_lease, require_active_session_id,
    write_active_task_workspace_lease,
};
use crate::local::{clear_local_state, inspect_local_state, local_state_path};
use crate::model::{KimuraConfig, TaskFile, TaskPauseResult, TaskStartResult};
use crate::task_runtime::clear_task_runtime_bindings_except;
use crate::task_store::{
    find_task_path_by_id, load_task, parse_task_file, resolve_task_path, write_task_file,
};
use crate::task_workspace::{
    ensure_managed_task_workspace_home, ensure_task_workspace_home,
};
use crate::vcs::current_jj_change_id_in;
use crate::wire::WorkspaceStateDto;
use crate::workspace::{
    apply_workspace_permission_friction, clear_workspace_permission_friction,
    read_workspace_state, workspace_root_for, workspace_state_path, write_workspace_state,
    write_workspace_task_id,
};

#[derive(Debug, Clone, Copy)]
enum ForcedTaskOperation {
    Pause,
}

impl ForcedTaskOperation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pause => "pause",
        }
    }

    fn command_hint(self, task_id: &str) -> String {
        format!("kimura task {} {} --force", self.as_str(), task_id)
    }
}

#[derive(Debug, Serialize)]
struct RecoveryArtifact<'a> {
    task_id: &'a str,
    workspace: &'a str,
    workspace_root: String,
    action: &'a str,
    forced_at: String,
    local_mode: &'a str,
    local_description: &'a str,
}

fn recovery_artifacts_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("runtime").join("recoveries")
}

fn write_recovery_artifact(
    repo_root: &Path,
    task_id: &str,
    workspace_name: &str,
    workspace_root: &Path,
    operation: ForcedTaskOperation,
    local_state: Option<&crate::model::LocalRuntimeState>,
) -> Result<PathBuf> {
    let recoveries_dir = recovery_artifacts_dir(repo_root);
    fs::create_dir_all(&recoveries_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", recoveries_dir.display()),
        source,
    })?;
    let timestamp = Utc::now().format("%Y%m%dT%H%M%S%.fZ").to_string();
    let path = recoveries_dir.join(format!("{timestamp}-{task_id}-{}.json", operation.as_str()));
    let (local_mode, local_description) = match local_state {
        Some(state) => (
            match state.mode {
                crate::model::LocalMode::Do => "do",
                crate::model::LocalMode::Try => "try",
            },
            state.description.as_str(),
        ),
        None => ("", ""),
    };
    let rendered = serde_json::to_string_pretty(&RecoveryArtifact {
        task_id,
        workspace: workspace_name,
        workspace_root: crate::execution_auth::normalized_path_string(workspace_root),
        action: operation.as_str(),
        forced_at: Utc::now().to_rfc3339(),
        local_mode,
        local_description,
    })
    .map_err(|source| KimuraError::JsonSerialize {
        context: format!("recovery artifact {}", path.display()),
        source,
    })?;
    fs::write(&path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    Ok(path)
}

fn force_pause_task_with_recovery(repo_root: &Path, task: &mut TaskFile) -> Result<TaskPauseResult> {
    if task.jj.workspace.trim().is_empty() {
        return Err(TaskStateError::WorkspaceHasNoActiveTask {
            workspace: "default".to_string(),
        }
        .into());
    }
    ensure_recovery_key_from_stdin(&ForcedTaskOperation::Pause.command_hint(&task.id))?;
    let workspace_name = task.jj.workspace.clone();
    let workspace_root = workspace_root_for(repo_root, &workspace_name)?;
    let state_path = workspace_state_path(repo_root, &workspace_name);
    let workspace_state = read_workspace_state(&state_path);
    if workspace_state.task_id != task.id {
        return Err(TaskStateError::WorkspaceHasNoActiveTask {
            workspace: workspace_name,
        }
        .into());
    }
    let local_state = inspect_local_state(repo_root, &task.jj.workspace)?.state;
    force_revoke_task_workspace_authority(
        repo_root,
        &task.jj.workspace,
        &workspace_root,
        &task.id,
    )?;
    clear_local_state(&local_state_path(repo_root, &task.jj.workspace))?;
    write_workspace_state(
        &state_path,
        &WorkspaceStateDto {
            task_id: task.id.clone(),
            paused: true,
        },
    )?;
    task.jj.change_id = current_jj_change_id_in(&workspace_root)?;
    write_task_file(task)?;
    apply_workspace_permission_friction(repo_root, &workspace_root)?;
    let _artifact = write_recovery_artifact(
        repo_root,
        &task.id,
        &task.jj.workspace,
        &workspace_root,
        ForcedTaskOperation::Pause,
        local_state.as_ref(),
    )?;
    Ok(TaskPauseResult {
        task: task.clone(),
        workspace_root,
    })
}

fn pause_task_internal(repo_root: &Path, task: &mut TaskFile) -> Result<TaskPauseResult> {
    if task.jj.workspace.trim().is_empty() {
        return Err(TaskStateError::WorkspaceHasNoActiveTask {
            workspace: "default".to_string(),
        }
        .into());
    }
    let workspace_name = task.jj.workspace.clone();
    let workspace_root = workspace_root_for(repo_root, &workspace_name)?;
    let state_path = workspace_state_path(repo_root, &workspace_name);
    let workspace_state = read_workspace_state(&state_path);
    if workspace_state.task_id != task.id {
        return Err(TaskStateError::WorkspaceHasNoActiveTask {
            workspace: workspace_name,
        }
        .into());
    }
    let local_state = inspect_local_state(repo_root, &task.jj.workspace)?;
    if local_state.state.is_some() {
        return Err(TaskStateError::PauseWhileLocalExecutionActive {
            workspace: task.jj.workspace.clone(),
        }
        .into());
    }
    let _execution_authorization_status = release_execution_authorization(
        repo_root,
        &task.jj.workspace,
        &workspace_root,
        &task.id,
    )?;
    crate::lease_registry::clear_active_task_workspace_lease_if_matches(
        repo_root,
        &task.jj.workspace,
        &workspace_root,
        &task.id,
    )?;
    write_workspace_state(
        &state_path,
        &WorkspaceStateDto {
            task_id: task.id.clone(),
            paused: true,
        },
    )?;
    task.jj.change_id = current_jj_change_id_in(&workspace_root)?;
    write_task_file(task)?;
    apply_workspace_permission_friction(repo_root, &workspace_root)?;
    Ok(TaskPauseResult {
        task: task.clone(),
        workspace_root,
    })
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
    let state_path = workspace_state_path(repo_root, &target_workspace_name);
    let workspace_state = read_workspace_state(&state_path);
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
    write_workspace_task_id(&state_path, task_id)?;
    let session_credential_path = create_task_session_credential(
        repo_root,
        &target_workspace_name,
        &target_workspace_root,
        task_id,
    )?;
    let session_id = require_active_session_id(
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
        &session_id,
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
    let state_path = workspace_state_path(repo_root, &target_workspace_name);
    let workspace_state = read_workspace_state(&state_path);
    clear_workspace_permission_friction(repo_root, &target_workspace_root)?;
    clear_task_runtime_bindings_except(repo_root, &task.id, Some(&target_workspace_name))?;
    task.jj.workspace = target_workspace_name.clone();
    task.jj.change_id = current_jj_change_id_in(&target_workspace_root)?;
    write_task_file(&task)?;
    if workspace_state.paused {
        write_workspace_state(
            &state_path,
            &WorkspaceStateDto {
                task_id: task_id.to_string(),
                paused: true,
            },
        )?;
        crate::workspace::apply_workspace_permission_friction(repo_root, &target_workspace_root)?;
    } else {
        write_workspace_task_id(&state_path, task_id)?;
    }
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
    load_workspace_task(repo_root, &workspace_state.task_id)
}

pub(crate) fn active_task_id(repo_root: &Path, workspace_name: &str) -> String {
    let workspace_state = read_workspace_state(&workspace_state_path(repo_root, workspace_name));
    if workspace_state.paused {
        String::new()
    } else {
        workspace_state.task_id
    }
}

pub(crate) fn paused_task(repo_root: &Path, workspace_name: &str) -> Result<Option<TaskFile>> {
    let workspace_state = read_workspace_state(&workspace_state_path(repo_root, workspace_name));
    if !workspace_state.paused {
        return Ok(None);
    }
    load_workspace_task(repo_root, &workspace_state.task_id)
}

fn load_workspace_task(repo_root: &Path, task_id: &str) -> Result<Option<TaskFile>> {
    if task_id.is_empty() {
        return Ok(None);
    }

    let task_path = resolve_task_path(repo_root, task_id).map_err(|error| match error {
        KimuraError::TaskState(TaskStateError::NotFound { .. }) => {
            TaskStateError::WorkspaceTaskFileMissing {
                task_id: task_id.to_string(),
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
    let session_credential_path = create_task_session_credential(
        repo_root,
        &workspace_name,
        &workspace_root,
        &task.id,
    )?;
    let session_id =
        require_active_session_id(repo_root, &workspace_name, &workspace_root, &task.id)?;
    write_active_task_workspace_lease(
        repo_root,
        &workspace_name,
        &workspace_root,
        &task.id,
        &session_id,
    )?;
    Ok(TaskStartResult {
        task,
        workspace_root,
        session_credential_path,
    })
}

pub(crate) fn auto_pause_prior_active_lease_if_needed(
    repo_root: &Path,
    target_workspace_name: &str,
    target_workspace_root: &Path,
    target_task_id: &str,
) -> Result<()> {
    let Some(binding) = crate::lease_registry::load_active_task_workspace_lease(repo_root)? else {
        return Ok(());
    };
    if binding.task_id == target_task_id
        && binding.workspace == target_workspace_name
        && binding.workspace_root
            == crate::execution_auth::normalized_path_string(target_workspace_root)
    {
        return Ok(());
    }

    let binding_workspace_root = std::path::PathBuf::from(&binding.workspace_root);
    let has_active_session_authority = crate::lease_session::read_active_session_id(
        repo_root,
        &binding.workspace,
        &binding_workspace_root,
        &binding.task_id,
    )?
    .is_some();
    if !has_active_session_authority {
        clear_active_task_workspace_lease(repo_root)?;
        return Ok(());
    }

    let local_state = inspect_local_state(repo_root, &binding.workspace)?;
    if local_state.state.is_some() {
        return Err(TaskStateError::SwitchTaskWhileLocalExecutionActive {
            workspace: binding.workspace,
            task_id: binding.task_id,
        }
        .into());
    }

    let mut prior_task = match load_task(repo_root, &binding.task_id) {
        Ok(task) => task,
        Err(KimuraError::TaskState(TaskStateError::NotFound { .. })) => {
            clear_active_task_workspace_lease(repo_root)?;
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    let _ = pause_task_internal(repo_root, &mut prior_task)?;
    Ok(())
}
