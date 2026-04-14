use std::env;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{KimuraError, Result};
use crate::wire::WorkspaceStateDto;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceInfo {
    pub name: String,
    pub root: PathBuf,
}

fn normalize_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn should_skip_workspace_entry(path: &Path) -> bool {
    matches!(path.file_name().and_then(|value| value.to_str()), Some(".jj"))
}

fn copy_entry(source: &Path, destination: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(source).map_err(|source_err| KimuraError::Io {
        context: format!("reading {}", source.display()),
        source: source_err,
    })?;

    if metadata.is_dir() {
        mirror_workspace_contents(source, destination)?;
        return Ok(());
    }

    if metadata.file_type().is_symlink() {
        #[cfg(unix)]
        {
            let target = fs::read_link(source).map_err(|source_err| KimuraError::Io {
                context: format!("reading symlink {}", source.display()),
                source: source_err,
            })?;
            if destination.exists() {
                remove_entry(destination)?;
            }
            symlink(&target, destination).map_err(|source_err| KimuraError::Io {
                context: format!("writing symlink {}", destination.display()),
                source: source_err,
            })?;
            return Ok(());
        }
        #[cfg(not(unix))]
        {
            return Err(KimuraError::ConfigShape(format!(
                "workspace symlink copy is unsupported on this platform: {}",
                source.display()
            )));
        }
    }

    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(|source_err| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source: source_err,
        })?;
    }
    fs::copy(source, destination).map_err(|source_err| KimuraError::Io {
        context: format!("copying {} to {}", source.display(), destination.display()),
        source: source_err,
    })?;
    let permissions = metadata.permissions();
    fs::set_permissions(destination, permissions).map_err(|source_err| KimuraError::Io {
        context: format!("updating permissions on {}", destination.display()),
        source: source_err,
    })?;
    Ok(())
}

fn remove_entry(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    if metadata.is_dir() && !metadata.file_type().is_symlink() {
        fs::remove_dir_all(path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    } else {
        fs::remove_file(path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn mirror_workspace_contents(source_root: &Path, destination_root: &Path) -> Result<()> {
    fs::create_dir_all(destination_root).map_err(|source| KimuraError::Io {
        context: format!("creating {}", destination_root.display()),
        source,
    })?;

    let mut source_entries = std::collections::BTreeMap::new();
    for entry in fs::read_dir(source_root).map_err(|source| KimuraError::Io {
        context: format!("reading {}", source_root.display()),
        source,
    })? {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("reading {}", source_root.display()),
            source,
        })?;
        let path = entry.path();
        if should_skip_workspace_entry(&path) {
            continue;
        }
        source_entries.insert(entry.file_name(), path);
    }

    for entry in fs::read_dir(destination_root).map_err(|source| KimuraError::Io {
        context: format!("reading {}", destination_root.display()),
        source,
    })? {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("reading {}", destination_root.display()),
            source,
        })?;
        let path = entry.path();
        if should_skip_workspace_entry(&path) {
            continue;
        }
        if !source_entries.contains_key(&entry.file_name()) {
            remove_entry(&path)?;
        }
    }

    for (name, source_path) in source_entries {
        let destination_path = destination_root.join(name);
        copy_entry(&source_path, &destination_path)?;
    }

    Ok(())
}

pub fn clear_workspace_permission_friction(repo_root: &Path, workspace_root: &Path) -> Result<()> {
    if normalize_path(workspace_root) == normalize_path(repo_root) {
        return Ok(());
    }
    #[cfg(unix)]
    {
        let mut permissions = fs::metadata(workspace_root)
            .map_err(|source| KimuraError::Io {
                context: format!("reading {}", workspace_root.display()),
                source,
            })?
            .permissions();
        permissions.set_mode(0o700);
        fs::set_permissions(workspace_root, permissions).map_err(|source| KimuraError::Io {
            context: format!("updating permissions on {}", workspace_root.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn apply_workspace_permission_friction(repo_root: &Path, workspace_root: &Path) -> Result<()> {
    if normalize_path(workspace_root) == normalize_path(repo_root) {
        return Ok(());
    }
    #[cfg(unix)]
    {
        let mut permissions = fs::metadata(workspace_root)
            .map_err(|source| KimuraError::Io {
                context: format!("reading {}", workspace_root.display()),
                source,
            })?
            .permissions();
        permissions.set_mode(0o000);
        fs::set_permissions(workspace_root, permissions).map_err(|source| KimuraError::Io {
            context: format!("updating permissions on {}", workspace_root.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn current_workspace_name() -> String {
    if let Ok(value) = env::var("KIMURA_WORKSPACE_NAME") {
        if !value.trim().is_empty() {
            return value;
        }
    }

    let current_root = Command::new("jj").args(["workspace", "root"]).output();
    let listed = Command::new("jj")
        .args([
            "workspace",
            "list",
            "-T",
            "name ++ \"\\t\" ++ root ++ \"\\n\"",
        ])
        .output();
    if let (Ok(current_root), Ok(listed)) = (current_root, listed) {
        if current_root.status.success() && listed.status.success() {
            let current_root = normalize_path(Path::new(
                String::from_utf8_lossy(&current_root.stdout).trim(),
            ));
            for line in String::from_utf8_lossy(&listed.stdout).lines() {
                let Some((name, root)) = line.split_once('\t') else {
                    continue;
                };
                if normalize_path(Path::new(root.trim())) == current_root {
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
        .map(|output| normalize_path(Path::new(String::from_utf8_lossy(&output.stdout).trim())))
}

pub fn list_workspaces() -> Vec<WorkspaceInfo> {
    let output = Command::new("jj")
        .args([
            "workspace",
            "list",
            "-T",
            "name ++ \"\\t\" ++ root ++ \"\\n\"",
        ])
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
                root: normalize_path(Path::new(root.trim())),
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
            KimuraError::ConfigShape(format!(
                "workspace `{workspace_name}` is not available in this jj repo"
            ))
        })
}

pub fn workspace_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("workspaces")
        .join(format!("{workspace_name}.toml"))
}

pub fn read_workspace_state(path: &Path) -> WorkspaceStateDto {
    let Ok(raw) = fs::read_to_string(path) else {
        return WorkspaceStateDto::default();
    };
    toml::from_str::<WorkspaceStateDto>(&raw).unwrap_or_default()
}

pub fn read_workspace_task_id(path: &Path) -> String {
    read_workspace_state(path).task_id
}

pub fn write_workspace_state(path: &Path, state: &WorkspaceStateDto) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    let rendered = toml::to_string(&state).map_err(|source| KimuraError::TomlSerialize {
        context: format!("workspace state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

pub fn write_workspace_task_id(path: &Path, task_id: &str) -> Result<()> {
    write_workspace_state(
        path,
        &WorkspaceStateDto {
            task_id: task_id.to_string(),
            paused: false,
        },
    )
}
