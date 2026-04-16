/**
@module KIMURA.SUBSTRATE.LOCAL_RUNTIME_STATE
Persists and inspects user-local local-execution runtime state beneath the owned local-execution policy layer.
*/
// @fileimplements KIMURA.SUBSTRATE.LOCAL_RUNTIME_STATE
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{KimuraError, Result};
use crate::model::{LocalRuntimeState, LocalStatusResult};
use crate::state::repo_scoped_state_dir_under;
use crate::wire::LocalRuntimeStateDto;
use crate::workspace::{read_workspace_state, workspace_state_path};

pub(crate) fn local_runtime_dir_under(state_root: &Path, repo_root: &Path) -> PathBuf {
    repo_scoped_state_dir_under(state_root, repo_root, "local-runtime")
}

pub(crate) fn local_state_path_under(
    state_root: &Path,
    repo_root: &Path,
    workspace_name: &str,
) -> PathBuf {
    local_runtime_dir_under(state_root, repo_root).join(format!("{workspace_name}.toml"))
}

pub(crate) fn ensure_local_runtime_dir(repo_root: &Path) -> Result<()> {
    let path = local_runtime_dir_under(&crate::state::kimura_state_root()?, repo_root);
    fs::create_dir_all(&path).map_err(|source| KimuraError::Io {
        context: format!("creating {}", path.display()),
        source,
    })
}

pub fn local_state_path(repo_root: &Path, workspace_name: &str) -> Result<PathBuf> {
    Ok(local_state_path_under(
        &crate::state::kimura_state_root()?,
        repo_root,
        workspace_name,
    ))
}

pub fn load_local_state(path: &Path) -> Result<Option<LocalRuntimeState>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    if raw.trim().is_empty() {
        return Ok(None);
    }
    let state =
        toml::from_str::<LocalRuntimeStateDto>(&raw).map_err(|source| KimuraError::TomlParse {
            path: path.to_path_buf(),
            source,
        })?;
    Ok(Some(state.into()))
}

pub fn write_local_state(path: &Path, state: &LocalRuntimeState) -> Result<()> {
    let dto = LocalRuntimeStateDto::from(state);
    let rendered = toml::to_string(&dto).map_err(|source| KimuraError::TomlSerialize {
        context: format!("local state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

pub fn clear_local_state(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn inspect_local_state(repo_root: &Path, workspace_name: &str) -> Result<LocalStatusResult> {
    let state_path = local_state_path(repo_root, workspace_name)?;
    let workspace_state = read_workspace_state(&workspace_state_path(repo_root, workspace_name))?;
    Ok(LocalStatusResult {
        workspace: workspace_name.to_string(),
        state_path: state_path.clone(),
        active_task_id: if workspace_state.paused {
            String::new()
        } else {
            workspace_state.task_id
        },
        state: load_local_state(&state_path)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // @verifies TASK_WORKSPACE.CREDENTIALS.LOCAL_EXECUTION_RUNTIME_STATE_LIVES_IN_USER_LOCAL_XDG_STATE
    #[test]
    fn local_execution_runtime_state_paths_live_under_user_local_state_root() {
        let state_root = std::env::temp_dir().join("kimura-local-runtime-state-root");
        let repo_root = std::env::temp_dir().join("kimura-local-runtime-repo");

        let local_state = local_state_path_under(&state_root, &repo_root, "task-2");
        let execution_auth = crate::execution_auth::execution_authorization_path_under(
            &state_root,
            &repo_root,
            "task-2",
        );

        assert!(local_state.starts_with(&state_root));
        assert!(execution_auth.starts_with(&state_root));
        assert!(!local_state.starts_with(&repo_root));
        assert!(!execution_auth.starts_with(&repo_root));
    }
}
