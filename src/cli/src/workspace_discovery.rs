/**
@module KIMURA.SUBSTRATE.WORKSPACE_DISCOVERY
Resolves repo roots, JJ workspace identity, and launched workspace bindings so higher layers do not mix workspace-selection policy with raw VCS command wrappers.
*/
// @fileimplements KIMURA.SUBSTRATE.WORKSPACE_DISCOVERY
use std::env;
use std::path::{Path, PathBuf};

use crate::error::{KimuraError, Result};
use crate::state::normalized_path;
use crate::vcs::{run_command, run_command_in_dir};

const WORKSPACE_NAME_ENV: &str = "KIMURA_WORKSPACE_NAME";
const TASK_WORKSPACE_ROOT_ENV: &str = "KIMURA_TASK_WORKSPACE_ROOT";

fn invalid_launched_workspace_binding(context: impl Into<String>) -> KimuraError {
    KimuraError::ConfigShape(format!(
        "invalid launched workspace binding: {}",
        context.into()
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceInfo {
    pub name: String,
    pub root: PathBuf,
}

pub fn current_workspace_name() -> Result<String> {
    if let Some(value) = env::var_os(WORKSPACE_NAME_ENV) {
        let value = value.into_string().map_err(|_| {
            KimuraError::ConfigShape(format!("{WORKSPACE_NAME_ENV} contains non-UTF-8 data"))
        })?;
        if value.trim().is_empty() {
            return Err(KimuraError::ConfigShape(format!(
                "empty {WORKSPACE_NAME_ENV}"
            )));
        }
        return Ok(value);
    }

    if let Some(current_root) = current_workspace_root() {
        let workspaces = list_workspaces_strict()?;
        for workspace in workspaces {
            if workspace.root == current_root {
                return Ok(workspace.name);
            }
        }
        return Err(KimuraError::ConfigShape(format!(
            "could not determine current jj workspace name for {}",
            current_root.display()
        )));
    }

    Err(KimuraError::ConfigShape(
        "could not determine current jj workspace name".to_string(),
    ))
}

pub fn current_workspace_root() -> Option<PathBuf> {
    run_command("jj", &["workspace", "root"])
        .ok()
        .map(|output| normalized_path(Path::new(output.trim())))
}

fn workspace_listing_result_in(repo_root: Option<&Path>) -> Result<Vec<WorkspaceInfo>> {
    let args = [
        "workspace",
        "list",
        "-T",
        "name ++ \"\\t\" ++ root ++ \"\\n\"",
    ];
    let output = if let Some(repo_root) = repo_root {
        run_command_in_dir("jj", &args, repo_root)?
    } else {
        run_command("jj", &args)?
    };

    Ok(output
        .lines()
        .filter_map(|line| {
            let (name, root) = line.split_once('\t')?;
            Some(WorkspaceInfo {
                name: name.trim().to_string(),
                root: normalized_path(Path::new(root.trim())),
            })
        })
        .collect())
}

pub fn list_workspaces_strict() -> Result<Vec<WorkspaceInfo>> {
    workspace_listing_result_in(None)
}

pub fn list_workspaces_in(repo_root: &Path) -> Result<Vec<WorkspaceInfo>> {
    workspace_listing_result_in(Some(repo_root))
}

pub fn list_workspaces() -> Vec<WorkspaceInfo> {
    workspace_listing_result_in(None).unwrap_or_default()
}

pub fn workspace_root_for(repo_root: &Path, workspace_name: &str) -> Result<PathBuf> {
    if let Some(workspace_root) = launched_workspace_root_for(workspace_name)? {
        return Ok(workspace_root);
    }
    if workspace_name == "default" {
        return Ok(repo_root.to_path_buf());
    }
    list_workspaces_in(repo_root)?
        .into_iter()
        .find(|workspace| workspace.name == workspace_name)
        .map(|workspace| workspace.root)
        .ok_or_else(|| {
            KimuraError::ConfigShape(format!(
                "workspace `{workspace_name}` is not available in this jj repo"
            ))
        })
}

fn launched_workspace_root_for(workspace_name: &str) -> Result<Option<PathBuf>> {
    let launched_workspace = env::var_os(WORKSPACE_NAME_ENV);
    let workspace_root = env::var_os(TASK_WORKSPACE_ROOT_ENV);

    if launched_workspace.is_none() && workspace_root.is_none() {
        return Ok(None);
    }

    let launched_workspace = launched_workspace
        .ok_or_else(|| invalid_launched_workspace_binding(format!("missing {WORKSPACE_NAME_ENV}")))?
        .into_string()
        .map_err(|_| {
            invalid_launched_workspace_binding(format!(
                "{WORKSPACE_NAME_ENV} contains non-UTF-8 data"
            ))
        })?;
    if launched_workspace.trim().is_empty() {
        return Err(invalid_launched_workspace_binding(format!(
            "empty {WORKSPACE_NAME_ENV}"
        )));
    }
    if launched_workspace != workspace_name {
        return Ok(None);
    }

    let workspace_root = workspace_root
        .ok_or_else(|| {
            invalid_launched_workspace_binding(format!(
                "missing {TASK_WORKSPACE_ROOT_ENV} for {workspace_name}"
            ))
        })?
        .into_string()
        .map_err(|_| {
            invalid_launched_workspace_binding(format!(
                "{TASK_WORKSPACE_ROOT_ENV} contains non-UTF-8 data"
            ))
        })?;
    if workspace_root.trim().is_empty() {
        return Err(invalid_launched_workspace_binding(format!(
            "empty {TASK_WORKSPACE_ROOT_ENV} for {workspace_name}"
        )));
    }
    Ok(Some(normalized_path(Path::new(workspace_root.trim()))))
}

pub fn detect_jj_root(start: &Path) -> Option<PathBuf> {
    run_command_in_dir("jj", &["root"], start)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(|value| normalized_path(Path::new(value.trim())))
}

pub fn detect_git_root(start: &Path) -> Option<PathBuf> {
    run_command_in_dir("git", &["rev-parse", "--show-toplevel"], start)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(|value| normalized_path(Path::new(value.trim())))
}
