/**
@module KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.ACTIVE_SESSION_REGISTRY
Tracks the current active task-workspace session id for each repo/workspace/task binding in user-local XDG state.
*/
// @fileimplements KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.ACTIVE_SESSION_REGISTRY
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{KimuraError, Result};
use crate::state::{ensure_parent_dir, kimura_state_root, normalized_path_string};

fn active_session_dir_under(state_root: &Path) -> PathBuf {
    state_root.join("task-workspace-current")
}

fn active_session_key(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> String {
    let payload = format!(
        "{}\n{}\n{}\n{}\n",
        normalized_path_string(repo_root),
        workspace_name,
        normalized_path_string(workspace_root),
        task_id
    );
    hex::encode(Sha256::digest(payload.as_bytes()))
}

pub(crate) fn active_session_path(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<PathBuf> {
    Ok(active_session_path_under(
        &kimura_state_root()?,
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    ))
}

pub(crate) fn active_session_path_under(
    state_root: &Path,
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> PathBuf {
    active_session_dir_under(state_root).join(format!(
        "{}.txt",
        active_session_key(repo_root, workspace_name, workspace_root, task_id)
    ))
}

pub(crate) fn read_active_session_id(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<Option<String>> {
    let path = active_session_path(repo_root, workspace_name, workspace_root, task_id)?;
    let raw = match fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(KimuraError::Io {
                context: format!("reading {}", path.display()),
                source,
            });
        }
    };
    let session_id = raw.trim().to_string();
    if session_id.is_empty() {
        return Ok(None);
    }
    Ok(Some(session_id))
}

pub(crate) fn write_active_session_id(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    session_id: &str,
) -> Result<()> {
    let path = active_session_path(repo_root, workspace_name, workspace_root, task_id)?;
    ensure_parent_dir(&path)?;
    fs::write(&path, format!("{session_id}\n")).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    #[cfg(unix)]
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).map_err(|source| {
        KimuraError::Io {
            context: format!("chmod {}", path.display()),
            source,
        }
    })?;
    Ok(())
}

pub(crate) fn clear_active_session_id(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<()> {
    let path = active_session_path(repo_root, workspace_name, workspace_root, task_id)?;
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_missing_active_session_id_returns_none() {
        let root = std::env::temp_dir().join(format!(
            "kimura-active-session-read-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system time should be after epoch")
                .as_nanos()
        ));
        let repo_root = root.join("repo");
        let workspace_root = repo_root.clone();
        let result = read_active_session_id(&repo_root, "default", &workspace_root, "1")
            .expect("missing active session read should succeed");
        assert!(result.is_none());
    }

    #[test]
    fn clearing_missing_active_session_id_is_successful() {
        let root = std::env::temp_dir().join(format!(
            "kimura-active-session-clear-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system time should be after epoch")
                .as_nanos()
        ));
        let repo_root = root.join("repo");
        let workspace_root = repo_root.clone();
        clear_active_session_id(&repo_root, "default", &workspace_root, "1")
            .expect("clearing missing active session should succeed");
    }
}
