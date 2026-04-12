use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::Serialize;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::lease::{
    clear_active_task_workspace_lease, clear_active_task_workspace_lease_if_matches,
    clear_lease_state, ensure_recovery_key_from_stdin, force_revoke_task_workspace_authority,
    load_active_task_workspace_lease, release_lease,
};
use crate::local::{clear_local_state, inspect_local_state, local_state_path};
use crate::model::{LocalMode, LocalRuntimeState, TaskFile, TaskPauseResult};
use crate::task_store::{load_task, write_task_file};
use crate::vcs::current_jj_change_id_in;
use crate::wire::WorkspaceStateDto;
use crate::workspace::{
    apply_workspace_permission_friction, read_workspace_state, workspace_root_for,
    workspace_state_path, write_workspace_state,
};

#[derive(Debug, Clone, Copy)]
enum ForcedTaskOperation {
    Pause,
    Cancel,
}

impl ForcedTaskOperation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pause => "pause",
            Self::Cancel => "cancel",
        }
    }

    fn command_hint(self, task_id: &str) -> String {
        format!("kimura task {} {} --force", self.as_str(), task_id)
    }
}

#[derive(Debug, Serialize)]
struct RepairArtifact<'a> {
    task_id: &'a str,
    workspace: &'a str,
    workspace_root: String,
    action: &'a str,
    forced_at: String,
    local_mode: &'a str,
    local_description: &'a str,
}

fn repair_artifacts_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("runtime").join("repairs")
}

fn write_repair_artifact(
    repo_root: &Path,
    task_id: &str,
    workspace_name: &str,
    workspace_root: &Path,
    operation: ForcedTaskOperation,
    local_state: Option<&LocalRuntimeState>,
) -> Result<PathBuf> {
    let repairs_dir = repair_artifacts_dir(repo_root);
    fs::create_dir_all(&repairs_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", repairs_dir.display()),
        source,
    })?;
    let timestamp = Utc::now().format("%Y%m%dT%H%M%S%.fZ").to_string();
    let path = repairs_dir.join(format!("{timestamp}-{task_id}-{}.json", operation.as_str()));
    let (local_mode, local_description) = match local_state {
        Some(state) => (
            match state.mode {
                LocalMode::Do => "do",
                LocalMode::Try => "try",
            },
            state.description.as_str(),
        ),
        None => ("", ""),
    };
    let rendered = serde_json::to_string_pretty(&RepairArtifact {
        task_id,
        workspace: workspace_name,
        workspace_root: crate::lease::normalized_path_string(workspace_root),
        action: operation.as_str(),
        forced_at: Utc::now().to_rfc3339(),
        local_mode,
        local_description,
    })
    .map_err(|source| KimuraError::JsonSerialize {
        context: format!("repair artifact {}", path.display()),
        source,
    })?;
    fs::write(&path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    Ok(path)
}

pub fn clear_task_runtime_bindings_except(
    repo_root: &Path,
    task_id: &str,
    keep_workspace: Option<&str>,
) -> Result<Vec<String>> {
    let workspaces_dir = repo_root.join(".kimura").join("workspaces");
    let mut cleared = Vec::new();
    let Ok(entries) = fs::read_dir(&workspaces_dir) else {
        return Ok(cleared);
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        let Some(workspace_name) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        if keep_workspace.is_some_and(|value| value == workspace_name) {
            continue;
        }
        let state = read_workspace_state(&path);
        if state.task_id != task_id {
            continue;
        }

        write_workspace_state(&path, &WorkspaceStateDto::default())?;
        clear_lease_state(&crate::lease::lease_state_path(repo_root, workspace_name))?;
        clear_local_state(&local_state_path(repo_root, workspace_name))?;
        cleared.push(workspace_name.to_string());
    }

    cleared.sort();
    Ok(cleared)
}

pub fn clear_task_runtime_bindings(repo_root: &Path, task_id: &str) -> Result<Vec<String>> {
    clear_task_runtime_bindings_except(repo_root, task_id, None)
}

pub fn force_pause_task_with_recovery(
    repo_root: &Path,
    task: &mut TaskFile,
) -> Result<TaskPauseResult> {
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
    let _artifact = write_repair_artifact(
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

pub fn pause_task_internal(repo_root: &Path, task: &mut TaskFile) -> Result<TaskPauseResult> {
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
    let _lease_status = release_lease(repo_root, &task.jj.workspace, &workspace_root, &task.id)?;
    clear_active_task_workspace_lease_if_matches(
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

pub fn auto_pause_prior_active_lease_if_needed(
    repo_root: &Path,
    target_workspace_name: &str,
    target_workspace_root: &Path,
    target_task_id: &str,
) -> Result<()> {
    let Some(binding) = load_active_task_workspace_lease(repo_root)? else {
        return Ok(());
    };
    if binding.task_id == target_task_id
        && binding.workspace == target_workspace_name
        && binding.workspace_root == crate::lease::normalized_path_string(target_workspace_root)
    {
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

pub fn clear_task_runtime_bindings_for_cancel(
    repo_root: &Path,
    task_id: &str,
    force: bool,
) -> Result<Vec<String>> {
    let workspaces_dir = repo_root.join(".kimura").join("workspaces");
    let mut cleared = Vec::new();
    let Ok(entries) = fs::read_dir(&workspaces_dir) else {
        return Ok(cleared);
    };
    let mut recovery_validated = false;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        let Some(workspace_name) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        let state = read_workspace_state(&path);
        if state.task_id != task_id {
            continue;
        }

        let workspace_root = workspace_root_for(repo_root, workspace_name)?;
        let local_state = inspect_local_state(repo_root, workspace_name)?.state;
        let needs_authority_cleanup = local_state.is_some()
            || crate::lease::inspect_lease(repo_root, workspace_name)?
                .lease
                .is_some();

        if needs_authority_cleanup {
            match release_lease(repo_root, workspace_name, &workspace_root, task_id) {
                Ok(_) => {}
                Err(
                    KimuraError::TaskState(TaskStateError::MissingSessionCredential { .. })
                    | KimuraError::TaskState(TaskStateError::SessionCredentialMismatch { .. })
                    | KimuraError::TaskState(TaskStateError::InvalidLeaseSignature { .. }),
                ) if force => {
                    if !recovery_validated {
                        ensure_recovery_key_from_stdin(
                            &ForcedTaskOperation::Cancel.command_hint(task_id),
                        )?;
                        recovery_validated = true;
                    }
                    force_revoke_task_workspace_authority(
                        repo_root,
                        workspace_name,
                        &workspace_root,
                        task_id,
                    )?;
                    let _artifact = write_repair_artifact(
                        repo_root,
                        task_id,
                        workspace_name,
                        &workspace_root,
                        ForcedTaskOperation::Cancel,
                        local_state.as_ref(),
                    )?;
                }
                Err(error) => return Err(error),
            }
        }

        write_workspace_state(&path, &WorkspaceStateDto::default())?;
        clear_lease_state(&crate::lease::lease_state_path(repo_root, workspace_name))?;
        clear_local_state(&local_state_path(repo_root, workspace_name))?;
        clear_active_task_workspace_lease_if_matches(
            repo_root,
            workspace_name,
            &workspace_root,
            task_id,
        )?;
        cleared.push(workspace_name.to_string());
    }

    cleared.sort();
    Ok(cleared)
}
