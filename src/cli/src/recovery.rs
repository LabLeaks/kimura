/**
@module KIMURA.RUNTIME.RECOVERY
Provides the narrow human override path for stranded tasks when ordinary authority is lost, instead of broad privileged mutation over normal workflow.
*/
// @fileimplements KIMURA.RUNTIME.RECOVERY
use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::Serialize;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::execution_auth::{
    clear_execution_authorization_file, execution_authorization_path, normalized_path_string,
};
use crate::lease_registry::clear_active_task_workspace_lease_if_matches;
use crate::lease_session::revoke_task_session_credentials;
use crate::local_types::{LocalMode, LocalRuntimeState};
use crate::state::{read_or_create_secret, recovery_key_path};

#[derive(Debug, Clone, Copy)]
pub(crate) enum ForcedTaskOperation {
    Pause,
    Cancel,
}

impl ForcedTaskOperation {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Pause => "pause",
            Self::Cancel => "cancel",
        }
    }

    pub(crate) fn command_hint(self, task_id: &str) -> String {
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

fn recovery_key() -> Result<(PathBuf, Vec<u8>)> {
    let path = recovery_key_path()?;
    let key = read_or_create_secret(&path, "recovery key")?;
    Ok((path, key))
}

pub(crate) fn ensure_recovery_key_from_stdin(command: &str) -> Result<()> {
    let (path, expected) = recovery_key()?;
    if io::stdin().is_terminal() {
        return Err(TaskStateError::ForceRequiresRecoveryKey {
            command: command.to_string(),
            path,
        }
        .into());
    }

    let mut provided = Vec::new();
    io::stdin()
        .read_to_end(&mut provided)
        .map_err(|source| KimuraError::Io {
            context: "reading recovery key from stdin".to_string(),
            source,
        })?;
    if provided.is_empty() {
        return Err(TaskStateError::ForceRequiresRecoveryKey {
            command: command.to_string(),
            path,
        }
        .into());
    }
    if provided != expected {
        return Err(TaskStateError::InvalidRecoveryKey {
            command: command.to_string(),
            path,
        }
        .into());
    }
    Ok(())
}

pub(crate) fn force_revoke_task_workspace_authority(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<()> {
    let mut failures = Vec::new();
    let authorization_path = execution_authorization_path(repo_root, workspace_name)?;

    if let Err(error) = clear_execution_authorization_file(&authorization_path) {
        failures.push(error.to_string());
    }
    if let Err(error) =
        revoke_task_session_credentials(repo_root, workspace_name, workspace_root, task_id)
    {
        failures.push(error.to_string());
    }
    if let Err(error) = clear_active_task_workspace_lease_if_matches(
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    ) {
        failures.push(error.to_string());
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(TaskStateError::ForcedRecoveryCleanupIncomplete {
            workspace: workspace_name.to_string(),
            details: failures.join("; "),
        }
        .into())
    }
}

pub(crate) fn write_recovery_artifact(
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
        workspace_root: normalized_path_string(workspace_root),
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
