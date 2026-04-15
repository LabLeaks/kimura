/**
@module KIMURA.SUBSTRATE.WORKSPACE
Provides low-level managed workspace filesystem helpers and workspace-state persistence without owning higher-level task or fork policy.
*/
// @fileimplements KIMURA.SUBSTRATE.WORKSPACE
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::error::{KimuraError, Result};
use crate::wire::WorkspaceStateDto;

fn normalize_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn copy_entry<Skip>(source: &Path, destination: &Path, should_skip: &Skip) -> Result<()>
where
    Skip: Fn(&Path) -> bool,
{
    let metadata = fs::symlink_metadata(source).map_err(|source_err| KimuraError::Io {
        context: format!("reading {}", source.display()),
        source: source_err,
    })?;

    if metadata.is_dir() {
        sync_directory_contents(source, destination, should_skip)?;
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

pub(crate) fn sync_directory_contents<Skip>(
    source_root: &Path,
    destination_root: &Path,
    should_skip: &Skip,
) -> Result<()>
where
    Skip: Fn(&Path) -> bool,
{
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
        if should_skip(&path) {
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
        if should_skip(&path) {
            continue;
        }
        if !source_entries.contains_key(&entry.file_name()) {
            remove_entry(&path)?;
        }
    }

    for (name, source_path) in source_entries {
        let destination_path = destination_root.join(name);
        copy_entry(&source_path, &destination_path, should_skip)?;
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

pub fn workspace_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("workspaces")
        .join(format!("{workspace_name}.toml"))
}

pub fn read_workspace_state(path: &Path) -> Result<WorkspaceStateDto> {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
            return Ok(WorkspaceStateDto::default());
        }
        Err(source) => {
            return Err(KimuraError::Io {
                context: format!("reading {}", path.display()),
                source,
            });
        }
    };
    toml::from_str::<WorkspaceStateDto>(&raw).map_err(|source| KimuraError::TomlParse {
        path: path.to_path_buf(),
        source,
    })
}

pub fn read_workspace_task_id(path: &Path) -> Result<String> {
    Ok(read_workspace_state(path)?.task_id)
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
