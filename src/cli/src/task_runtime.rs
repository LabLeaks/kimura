/**
@module KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.RUNTIME_BINDINGS
Clears and repairs per-workspace runtime bindings during cancel and recovery-sensitive lifecycle paths.
*/
// @fileimplements KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.RUNTIME_BINDINGS
use std::fs;
use std::path::Path;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::execution_auth::{clear_execution_authorization_file, release_execution_authorization};
use crate::lease_registry::clear_active_task_workspace_lease_if_matches;
use crate::local::{clear_local_state, inspect_local_state, local_state_path};
use crate::recovery::{
    ensure_recovery_key_from_stdin, force_revoke_task_workspace_authority, write_recovery_artifact,
    ForcedTaskOperation,
};
use crate::wire::WorkspaceStateDto;
use crate::workspace::{read_workspace_state, write_workspace_state};
use crate::workspace_discovery::workspace_root_for;

pub fn clear_task_runtime_bindings_except(
    repo_root: &Path,
    task_id: &str,
    keep_workspace: Option<&str>,
) -> Result<Vec<String>> {
    let workspaces_dir = repo_root.join(".kimura").join("workspaces");
    let mut cleared = Vec::new();
    let entries = match fs::read_dir(&workspaces_dir) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(cleared),
        Err(source) => {
            return Err(KimuraError::Io {
                context: format!("reading {}", workspaces_dir.display()),
                source,
            });
        }
    };

    for entry in entries {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("iterating {}", workspaces_dir.display()),
            source,
        })?;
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
        let state = read_workspace_state(&path)?;
        if state.task_id != task_id {
            continue;
        }

        write_workspace_state(&path, &WorkspaceStateDto::default())?;
        clear_execution_authorization_file(&crate::execution_auth::execution_authorization_path(
            repo_root,
            workspace_name,
        )?)?;
        clear_local_state(&local_state_path(repo_root, workspace_name)?)?;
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
    let entries = match fs::read_dir(&workspaces_dir) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(cleared),
        Err(source) => {
            return Err(KimuraError::Io {
                context: format!("reading {}", workspaces_dir.display()),
                source,
            });
        }
    };
    let mut recovery_validated = false;

    for entry in entries {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("iterating {}", workspaces_dir.display()),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        let Some(workspace_name) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        let state = read_workspace_state(&path)?;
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
            match release_execution_authorization(
                repo_root,
                workspace_name,
                &workspace_root,
                task_id,
            ) {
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
        clear_execution_authorization_file(&crate::execution_auth::execution_authorization_path(
            repo_root,
            workspace_name,
        )?)?;
        clear_local_state(&local_state_path(repo_root, workspace_name)?)?;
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
