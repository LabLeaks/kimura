/**
@module KIMURA.SUBSTRATE.TASK_WORKSPACES
Provides managed task-workspace home creation, reuse, forgetting, and cleanup helpers.
*/
// @fileimplements KIMURA.SUBSTRATE.TASK_WORKSPACES
use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use crate::error::{KimuraError, Result};
use crate::model::TaskFile;
use crate::task_store::load_task;
use crate::vcs::{jj_workspace_add_from, jj_workspace_forget};
use crate::workspace::{read_workspace_state, workspace_state_path};
use crate::workspace_control_plane::{
    apply_workspace_permission_friction, clear_workspace_permission_friction,
    with_repo_control_plane_write_access,
};
use crate::workspace_discovery::{current_workspace_root, list_workspaces_strict, WorkspaceInfo};

pub(crate) fn default_task_workspace_name(task_id: &str) -> String {
    format!("task-{task_id}")
}

pub(crate) fn managed_workspace_root_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura-workspaces")
}

pub(crate) fn managed_workspace_path_for_name(repo_root: &Path, workspace_name: &str) -> PathBuf {
    managed_workspace_root_dir(repo_root).join(workspace_name)
}

pub(crate) fn ensure_managed_workspace_ignore_entry(repo_root: &Path) -> Result<()> {
    let path = repo_root.join(".gitignore");
    with_repo_control_plane_write_access(repo_root, || {
        let mut existing = if path.exists() {
            fs::read_to_string(&path).map_err(|source| KimuraError::Io {
                context: format!("reading {}", path.display()),
                source,
            })?
        } else {
            String::new()
        };
        if existing
            .lines()
            .any(|line| line.trim() == ".kimura-workspaces/")
        {
            return Ok(());
        }
        if !existing.is_empty() && !existing.ends_with('\n') {
            existing.push('\n');
        }
        existing.push_str(".kimura-workspaces/\n");
        fs::write(&path, existing).map_err(|source| KimuraError::Io {
            context: format!("writing {}", path.display()),
            source,
        })?;
        Ok(())
    })
}

pub(crate) fn managed_workspace_path(repo_root: &Path, task_id: &str) -> PathBuf {
    managed_workspace_path_for_name(repo_root, &default_task_workspace_name(task_id))
}

pub(crate) fn cleanup_managed_workspace(repo_root: &Path, workspace_name: &str) -> Result<()> {
    if workspace_name == "default" {
        return Ok(());
    }
    let workspace_root = managed_workspace_path_for_name(repo_root, workspace_name);
    if current_workspace_root()
        .as_deref()
        .is_some_and(|current_root| current_root == workspace_root)
    {
        std::env::set_current_dir(repo_root).map_err(|source| KimuraError::Io {
            context: format!("switching current directory to {}", repo_root.display()),
            source,
        })?;
    }
    if workspace_root.exists() {
        clear_workspace_permission_friction(repo_root, &workspace_root)?;
    }
    if list_workspaces_strict()?
        .iter()
        .any(|workspace| workspace.name == workspace_name)
    {
        jj_workspace_forget(repo_root, workspace_name)?;
    }
    if workspace_root.exists() {
        fs::remove_dir_all(&workspace_root).map_err(|source| KimuraError::Io {
            context: format!("removing {}", workspace_root.display()),
            source,
        })?;
    }
    Ok(())
}

pub(crate) fn ensure_task_workspace_home(
    repo_root: &Path,
    task: &TaskFile,
    _current_workspace_name: &str,
) -> Result<(String, PathBuf)> {
    ensure_task_workspace_home_internal(repo_root, task)
}

fn ensure_task_workspace_home_internal(
    repo_root: &Path,
    task: &TaskFile,
) -> Result<(String, PathBuf)> {
    let workspaces = list_workspaces_strict()?;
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
    let workspace_path = managed_workspace_path_for_name(repo_root, &workspace_name);
    if !workspaces
        .iter()
        .any(|workspace| workspace.name == workspace_name)
    {
        ensure_managed_workspace_ignore_entry(repo_root)?;
        let (source_cwd, reapply_friction) = workspace_add_origin_for_task(repo_root, task)?;
        let add_result = jj_workspace_add_from(&source_cwd, &workspace_path, &workspace_name);
        if reapply_friction {
            apply_workspace_permission_friction(repo_root, &source_cwd)?;
        }
        if let Err(error) = add_result {
            if let Some(existing) = wait_for_materialized_workspace(&workspace_name) {
                return Ok((existing.name.clone(), existing.root.clone()));
            }
            return Err(error);
        }
    }
    Ok((workspace_name, workspace_path))
}

pub(crate) fn ensure_managed_task_workspace_home(
    repo_root: &Path,
    task: &TaskFile,
) -> Result<(String, PathBuf)> {
    ensure_task_workspace_home_internal(repo_root, task)
}

fn workspace_add_origin_for_task(repo_root: &Path, task: &TaskFile) -> Result<(PathBuf, bool)> {
    if task.parent_task.trim().is_empty() {
        return Ok((repo_root.to_path_buf(), false));
    }

    let parent = load_task(repo_root, &task.parent_task)?;
    if parent.jj.workspace.trim().is_empty() {
        return Ok((repo_root.to_path_buf(), false));
    }

    let (parent_workspace_name, parent_workspace_root) =
        ensure_managed_task_workspace_home(repo_root, &parent)?;
    let parent_state =
        read_workspace_state(&workspace_state_path(repo_root, &parent_workspace_name))?;
    if parent_state.paused {
        clear_workspace_permission_friction(repo_root, &parent_workspace_root)?;
    }
    Ok((parent_workspace_root, parent_state.paused))
}

fn wait_for_materialized_workspace(workspace_name: &str) -> Option<WorkspaceInfo> {
    for _ in 0..20 {
        if let Ok(workspaces) = list_workspaces_strict() {
            if let Some(existing) = workspaces
                .into_iter()
                .find(|workspace| workspace.name == workspace_name)
            {
                return Some(existing);
            }
        }
        sleep(Duration::from_millis(10));
    }
    None
}
