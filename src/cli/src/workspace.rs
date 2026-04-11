use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{Result, TjjError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceInfo {
    pub name: String,
    pub root: PathBuf,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct WorkspaceState {
    #[serde(default)]
    task_id: String,
}

pub fn current_workspace_name() -> String {
    if let Ok(value) = env::var("TJJ_WORKSPACE_NAME") {
        if !value.trim().is_empty() {
            return value;
        }
    }

    let current_root = Command::new("jj").args(["workspace", "root"]).output();
    let listed = Command::new("jj")
        .args(["workspace", "list", "-T", "name ++ \"\\t\" ++ root ++ \"\\n\""])
        .output();
    if let (Ok(current_root), Ok(listed)) = (current_root, listed) {
        if current_root.status.success() && listed.status.success() {
            let current_root = String::from_utf8_lossy(&current_root.stdout).trim().to_string();
            for line in String::from_utf8_lossy(&listed.stdout).lines() {
                let Some((name, root)) = line.split_once('\t') else {
                    continue;
                };
                if root.trim() == current_root {
                    return name.trim().to_string();
                }
            }
        }
    }

    "default".to_string()
}

pub fn current_workspace_root() -> Option<PathBuf> {
    Command::new("jj")
        .args(["workspace", "root"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| PathBuf::from(String::from_utf8_lossy(&output.stdout).trim().to_string()))
}

pub fn list_workspaces() -> Vec<WorkspaceInfo> {
    let output = Command::new("jj")
        .args(["workspace", "list", "-T", "name ++ \"\\t\" ++ root ++ \"\\n\""])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let (name, root) = line.split_once('\t')?;
            Some(WorkspaceInfo {
                name: name.trim().to_string(),
                root: PathBuf::from(root.trim()),
            })
        })
        .collect()
}

pub fn workspace_root_for(repo_root: &Path, workspace_name: &str) -> Result<PathBuf> {
    if workspace_name == "default" {
        return Ok(repo_root.to_path_buf());
    }
    list_workspaces()
        .into_iter()
        .find(|workspace| workspace.name == workspace_name)
        .map(|workspace| workspace.root)
        .ok_or_else(|| {
            TjjError::ConfigShape(format!(
                "workspace `{workspace_name}` is not available in this jj repo"
            ))
        })
}

pub fn workspace_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    repo_root
        .join(".tjj")
        .join("workspaces")
        .join(format!("{workspace_name}.toml"))
}

pub fn read_workspace_task_id(path: &Path) -> String {
    let Ok(raw) = fs::read_to_string(path) else {
        return String::new();
    };
    toml::from_str::<WorkspaceState>(&raw)
        .map(|state| state.task_id)
        .unwrap_or_default()
}

pub fn write_workspace_task_id(path: &Path, task_id: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| TjjError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    let state = WorkspaceState {
        task_id: task_id.to_string(),
    };
    let rendered = toml::to_string(&state).map_err(|source| TjjError::TomlSerialize {
        context: format!("workspace state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| TjjError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}
