use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{Result, TjjError};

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

    let output = Command::new("jj").args(["workspace", "list"]).output();
    if let Ok(output) = output {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let lines: Vec<&str> = stdout
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect();
            if lines.len() == 1 {
                if let Some((name, _rest)) = lines[0].split_once(':') {
                    return name.trim().to_string();
                }
            }
        }
    }

    "default".to_string()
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
