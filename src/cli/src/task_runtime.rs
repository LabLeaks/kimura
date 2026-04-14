use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::Serialize;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::execution_auth::{
    clear_execution_authorization_file, ensure_recovery_key_from_stdin,
    force_revoke_task_workspace_authority, release_execution_authorization,
};
use crate::lease_registry::clear_active_task_workspace_lease_if_matches;
use crate::local::{clear_local_state, inspect_local_state, local_state_path};
use crate::model::{LocalMode, LocalRuntimeState};
use crate::wire::WorkspaceStateDto;
use crate::workspace::{read_workspace_state, workspace_root_for, write_workspace_state};

#[derive(Debug, Clone, Copy)]
enum ForcedTaskOperation {
    Cancel,
}

impl ForcedTaskOperation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Cancel => "cancel",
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
    local_state: Option<&LocalRuntimeState>,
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
                LocalMode::Do => "do",
                LocalMode::Try => "try",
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
        clear_execution_authorization_file(
            &crate::execution_auth::execution_authorization_path(repo_root, workspace_name),
        )?;
        clear_local_state(&local_state_path(repo_root, workspace_name))?;
        cleared.push(workspace_name.to_string());
    }

    cleared.sort();
    Ok(cleared)
}

pub fn clear_task_runtime_bindings(repo_root: &Path, task_id: &str) -> Result<Vec<String>> {
    clear_task_runtime_bindings_except(repo_root, task_id, None)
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
            || crate::execution_auth::inspect_execution_authorization(repo_root, workspace_name)?
                .authorization
                .is_some();

        if needs_authority_cleanup {
            match release_execution_authorization(repo_root, workspace_name, &workspace_root, task_id) {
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
                    let _artifact = write_recovery_artifact(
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
        clear_execution_authorization_file(
            &crate::execution_auth::execution_authorization_path(repo_root, workspace_name),
        )?;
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
