/**
@module KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.LEASE_REGISTRY
Records the one active task-workspace lease holder per repo in user-local state.
*/
// @implements KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.LEASE_REGISTRY
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{KimuraError, Result, TaskStateError};

fn normalized_path_string(path: &Path) -> String {
    fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveLeaseBinding {
    pub repo_root: String,
    pub workspace: String,
    pub workspace_root: String,
    pub task_id: String,
    pub session_id: String,
}

fn active_lease_dir() -> Result<PathBuf> {
    Ok(crate::state::kimura_state_root()?.join("task-workspace-active"))
}

fn active_lease_path(repo_root: &Path) -> Result<PathBuf> {
    let repo_root = normalized_path_string(repo_root);
    let key = hex::encode(Sha256::digest(repo_root.as_bytes()));
    Ok(active_lease_dir()?.join(format!("{key}.json")))
}

pub fn load_active_task_workspace_lease(repo_root: &Path) -> Result<Option<ActiveLeaseBinding>> {
    let path = active_lease_path(repo_root)?;
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let binding = serde_json::from_str::<ActiveLeaseBinding>(&raw)
        .map_err(|source| KimuraError::JsonParse { path, source })?;
    Ok(Some(binding))
}

pub fn write_active_task_workspace_lease(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    session_id: &str,
) -> Result<()> {
    let path = active_lease_path(repo_root)?;
    crate::state::ensure_parent_dir(&path)?;
    let binding = ActiveLeaseBinding {
        repo_root: normalized_path_string(repo_root),
        workspace: workspace_name.to_string(),
        workspace_root: normalized_path_string(workspace_root),
        task_id: task_id.to_string(),
        session_id: session_id.to_string(),
    };
    let rendered =
        serde_json::to_string_pretty(&binding).map_err(|source| KimuraError::JsonSerialize {
            context: format!("active task-workspace lease {}", path.display()),
            source,
        })?;
    fs::write(&path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

pub fn clear_active_task_workspace_lease_if_matches(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<()> {
    let path = active_lease_path(repo_root)?;
    let Some(binding) = load_active_task_workspace_lease(repo_root)? else {
        return Ok(());
    };
    if binding.workspace == workspace_name
        && binding.workspace_root == normalized_path_string(workspace_root)
        && binding.task_id == task_id
    {
        fs::remove_file(&path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn clear_active_task_workspace_lease(repo_root: &Path) -> Result<()> {
    let path = active_lease_path(repo_root)?;
    if path.exists() {
        fs::remove_file(&path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn require_active_session_id(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<String> {
    crate::lease_session::read_active_session_id(
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    )?
    .ok_or_else(|| {
        TaskStateError::MissingSessionCredential {
            workspace: workspace_name.to_string(),
        }
        .into()
    })
}
