use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::error::{Result, TjjError};
use crate::model::{LeaseRuntimeState, LeaseStatusResult};
use crate::wire::LeaseRuntimeStateDto;
use crate::workspace::{read_workspace_task_id, workspace_state_path};

fn lease_runtime_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".tjj").join("runtime").join("leases")
}

pub fn lease_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    lease_runtime_dir(repo_root).join(format!("{workspace_name}.toml"))
}

fn ensure_lease_runtime_dir(repo_root: &Path) -> Result<()> {
    let path = lease_runtime_dir(repo_root);
    fs::create_dir_all(&path).map_err(|source| TjjError::Io {
        context: format!("creating {}", path.display()),
        source,
    })
}

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

pub fn load_lease_state(path: &Path) -> Result<Option<LeaseRuntimeState>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path).map_err(|source| TjjError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let state = toml::from_str::<LeaseRuntimeStateDto>(&raw).map_err(|source| TjjError::TomlParse {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(Some(state.into()))
}

pub fn write_lease_state(path: &Path, state: &LeaseRuntimeState) -> Result<()> {
    let dto = LeaseRuntimeStateDto::from(state);
    let rendered = toml::to_string(&dto).map_err(|source| TjjError::TomlSerialize {
        context: format!("lease state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| TjjError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

pub fn clear_lease_state(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| TjjError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn writes_are_authorized(lease: Option<&LeaseRuntimeState>, active_task_id: &str) -> bool {
    match lease {
        Some(state) => !active_task_id.is_empty() && state.task_id == active_task_id,
        _ => false,
    }
}

pub fn inspect_lease(repo_root: &Path, workspace_name: &str) -> Result<LeaseStatusResult> {
    ensure_lease_runtime_dir(repo_root)?;
    let lease_path = lease_state_path(repo_root, workspace_name);
    let lease = load_lease_state(&lease_path)?;
    let active_task_id = read_workspace_task_id(&workspace_state_path(repo_root, workspace_name));
    let writes_authorized = writes_are_authorized(lease.as_ref(), &active_task_id);

    Ok(LeaseStatusResult {
        workspace: workspace_name.to_string(),
        lease_path,
        active_task_id,
        writes_authorized,
        lease,
    })
}

pub fn acquire_task_lease(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    description: &str,
) -> Result<LeaseStatusResult> {
    ensure_lease_runtime_dir(repo_root)?;
    let lease_path = lease_state_path(repo_root, workspace_name);
    let state = LeaseRuntimeState {
        workspace: workspace_name.to_string(),
        task_id: task_id.to_string(),
        description: description.trim().to_string(),
        acquired_at: now_rfc3339(),
    };
    write_lease_state(&lease_path, &state)?;
    inspect_lease(repo_root, workspace_name)
}

pub fn release_lease(repo_root: &Path, workspace_name: &str) -> Result<LeaseStatusResult> {
    ensure_lease_runtime_dir(repo_root)?;
    clear_lease_state(&lease_state_path(repo_root, workspace_name))?;
    inspect_lease(repo_root, workspace_name)
}
