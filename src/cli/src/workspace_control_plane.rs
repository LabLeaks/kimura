/**
@module KIMURA.SUBSTRATE.WORKSPACE_CONTROL_PLANE
Coordinates repo and workspace control-plane locking plus permission-friction transitions around managed task workspaces.
*/
// @fileimplements KIMURA.SUBSTRATE.WORKSPACE_CONTROL_PLANE
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::error::{KimuraError, Result};
use crate::state::normalized_path;
use crate::workspace::read_workspace_state;

#[cfg(unix)]
fn set_entry_mode(path: &Path, mode: u32) -> Result<()> {
    let mut permissions = fs::metadata(path)
        .map_err(|source| KimuraError::Io {
            context: format!("reading {}", path.display()),
            source,
        })?
        .permissions();
    permissions.set_mode(mode);
    fs::set_permissions(path, permissions).map_err(|source| KimuraError::Io {
        context: format!("updating permissions on {}", path.display()),
        source,
    })
}

#[cfg(unix)]
fn set_tree_mode(root: &Path, dir_mode: u32, file_mode: u32) -> Result<()> {
    if !root.exists() {
        return Ok(());
    }
    let metadata = fs::symlink_metadata(root).map_err(|source| KimuraError::Io {
        context: format!("reading {}", root.display()),
        source,
    })?;
    if metadata.file_type().is_symlink() || metadata.is_file() {
        return set_entry_mode(root, file_mode);
    }

    set_entry_mode(root, dir_mode)?;
    for entry in fs::read_dir(root).map_err(|source| KimuraError::Io {
        context: format!("reading {}", root.display()),
        source,
    })? {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("reading {}", root.display()),
            source,
        })?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|source| KimuraError::Io {
            context: format!("reading {}", path.display()),
            source,
        })?;
        if metadata.file_type().is_symlink() || metadata.is_file() {
            set_entry_mode(&path, file_mode)?;
        } else if metadata.is_dir() {
            set_tree_mode(&path, dir_mode, file_mode)?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn set_tree_mode(root: &Path, _dir_mode: u32, _file_mode: u32) -> Result<()> {
    if !root.exists() {
        return Ok(());
    }
    let _ = fs::symlink_metadata(root).map_err(|source| KimuraError::Io {
        context: format!("reading {}", root.display()),
        source,
    })?;
    Ok(())
}

fn repo_control_plane_tasks_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("tasks")
}

fn set_repo_task_contract_mode(repo_root: &Path, dir_mode: u32, file_mode: u32) -> Result<()> {
    set_tree_mode(
        &repo_control_plane_tasks_dir(repo_root),
        dir_mode,
        file_mode,
    )
}

fn repo_control_plane_workspaces_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("workspaces")
}

fn repo_control_plane_gitignore(repo_root: &Path) -> PathBuf {
    repo_root.join(".gitignore")
}

fn workspace_control_plane_kimura_dir(workspace_root: &Path) -> PathBuf {
    workspace_root.join(".kimura")
}

fn workspace_control_plane_jj_dir(workspace_root: &Path) -> PathBuf {
    workspace_root.join(".jj")
}

fn workspace_jj_working_copy_dir(workspace_root: &Path) -> PathBuf {
    workspace_control_plane_jj_dir(workspace_root).join("working_copy")
}

fn ensure_directory(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(|source| KimuraError::Io {
        context: format!("creating {}", path.display()),
        source,
    })
}

fn repo_control_plane_lock_dir(repo_root: &Path) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("runtime")
        .join("locks")
        .join("repo-control-plane.lock")
}

const REPO_CONTROL_PLANE_LOCK_OWNER_FILE: &str = "owner";
const REPO_CONTROL_PLANE_LOCK_STALE_AFTER: Duration = Duration::from_secs(300);

fn unix_epoch_duration() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
}

#[derive(Debug)]
struct RepoControlPlaneWriteGuard {
    lock_dir: PathBuf,
}

impl Drop for RepoControlPlaneWriteGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.lock_dir);
    }
}

fn repo_control_plane_lock_owner_path(lock_dir: &Path) -> PathBuf {
    lock_dir.join(REPO_CONTROL_PLANE_LOCK_OWNER_FILE)
}

fn write_repo_control_plane_lock_owner(lock_dir: &Path) -> Result<()> {
    let started_at = unix_epoch_duration().as_secs();
    fs::write(
        repo_control_plane_lock_owner_path(lock_dir),
        format!("pid={}\nstarted_at={started_at}\n", std::process::id()),
    )
    .map_err(|source| KimuraError::Io {
        context: format!(
            "writing {}",
            repo_control_plane_lock_owner_path(lock_dir).display()
        ),
        source,
    })
}

fn parse_lock_owner_pid(lock_dir: &Path) -> Option<u32> {
    let raw = fs::read_to_string(repo_control_plane_lock_owner_path(lock_dir)).ok()?;
    raw.lines().find_map(|line| {
        line.strip_prefix("pid=")
            .and_then(|value| value.trim().parse::<u32>().ok())
    })
}

fn process_is_alive(pid: u32) -> bool {
    let mut command = Command::new("/bin/kill");
    command.arg("-0").arg(pid.to_string());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    command
        .status()
        .ok()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn repo_control_plane_lock_is_stale(lock_dir: &Path) -> bool {
    if let Some(pid) = parse_lock_owner_pid(lock_dir) {
        return !process_is_alive(pid);
    }
    fs::metadata(lock_dir)
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .map(|age| age >= REPO_CONTROL_PLANE_LOCK_STALE_AFTER)
        .unwrap_or(false)
}

fn acquire_repo_control_plane_write_lock(repo_root: &Path) -> Result<RepoControlPlaneWriteGuard> {
    let lock_dir = repo_control_plane_lock_dir(repo_root);
    if let Some(parent) = lock_dir.parent() {
        ensure_directory(parent)?;
    }
    for _ in 0..500 {
        match fs::create_dir(&lock_dir) {
            Ok(()) => {
                write_repo_control_plane_lock_owner(&lock_dir)?;
                return Ok(RepoControlPlaneWriteGuard { lock_dir });
            }
            Err(source) if source.kind() == std::io::ErrorKind::AlreadyExists => {
                if repo_control_plane_lock_is_stale(&lock_dir) {
                    fs::remove_dir_all(&lock_dir).map_err(|source| KimuraError::Io {
                        context: format!("removing stale {}", lock_dir.display()),
                        source,
                    })?;
                    continue;
                }
                sleep(Duration::from_millis(10));
            }
            Err(source) => {
                return Err(KimuraError::Io {
                    context: format!("acquiring {}", lock_dir.display()),
                    source,
                });
            }
        }
    }
    Err(KimuraError::ConfigShape(format!(
        "timed out acquiring repo control-plane write lock at {}",
        lock_dir.display()
    )))
}

fn active_workspace_binding_exists(repo_root: &Path) -> Result<bool> {
    let workspaces_dir = repo_control_plane_workspaces_dir(repo_root);
    let entries = match fs::read_dir(&workspaces_dir) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(source) => {
            return Err(KimuraError::Io {
                context: format!("reading {}", workspaces_dir.display()),
                source,
            });
        }
    };
    for entry in entries {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("iterating {}", workspaces_dir.display()),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        let state = read_workspace_state(&path)?;
        if !state.paused && !state.task_id.trim().is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn set_repo_control_plane_mode(
    repo_root: &Path,
    dir_mode: u32,
    file_mode: u32,
    include_workspaces: bool,
) -> Result<()> {
    #[cfg(unix)]
    {
        set_repo_task_contract_mode(repo_root, dir_mode, file_mode)?;
        if include_workspaces {
            set_tree_mode(
                &repo_control_plane_workspaces_dir(repo_root),
                dir_mode,
                file_mode,
            )?;
        }
        let gitignore = repo_control_plane_gitignore(repo_root);
        if gitignore.exists() {
            set_entry_mode(&gitignore, file_mode)?;
        }
    }
    Ok(())
}

pub(crate) fn clear_repo_control_plane_permission_friction(repo_root: &Path) -> Result<()> {
    set_repo_control_plane_mode(repo_root, 0o755, 0o644, true)
}

pub(crate) fn apply_repo_control_plane_permission_friction(repo_root: &Path) -> Result<()> {
    set_repo_control_plane_mode(repo_root, 0o555, 0o444, true)
}

pub(crate) fn sync_repo_control_plane_permission_friction(repo_root: &Path) -> Result<()> {
    if active_workspace_binding_exists(repo_root)? {
        apply_repo_control_plane_permission_friction(repo_root)
    } else {
        clear_repo_control_plane_permission_friction(repo_root)
    }
}

pub(crate) fn clear_repo_task_contract_permission_friction(repo_root: &Path) -> Result<()> {
    set_repo_control_plane_mode(repo_root, 0o755, 0o644, false)
}

pub(crate) fn apply_repo_task_contract_permission_friction(repo_root: &Path) -> Result<()> {
    set_repo_control_plane_mode(repo_root, 0o555, 0o444, false)
}

pub(crate) fn sync_repo_task_contract_permission_friction(repo_root: &Path) -> Result<()> {
    if active_workspace_binding_exists(repo_root)? {
        apply_repo_task_contract_permission_friction(repo_root)
    } else {
        clear_repo_task_contract_permission_friction(repo_root)
    }
}

pub(crate) fn with_repo_control_plane_write_access<T>(
    repo_root: &Path,
    op: impl FnOnce() -> Result<T>,
) -> Result<T> {
    let _guard = acquire_repo_control_plane_write_lock(repo_root)?;
    clear_repo_control_plane_permission_friction(repo_root)?;
    let result = op();
    let sync_result = sync_repo_control_plane_permission_friction(repo_root);
    match (result, sync_result) {
        (Ok(value), Ok(())) => Ok(value),
        (Ok(_), Err(error)) => Err(error),
        (Err(error), _) => Err(error),
    }
}

pub(crate) fn clear_workspace_permission_friction(
    repo_root: &Path,
    workspace_root: &Path,
) -> Result<()> {
    if normalized_path(workspace_root) == normalized_path(repo_root) {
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
        clear_active_workspace_control_plane_permission_friction(workspace_root)?;
    }
    Ok(())
}

pub(crate) fn apply_workspace_permission_friction(
    repo_root: &Path,
    workspace_root: &Path,
) -> Result<()> {
    if normalized_path(workspace_root) == normalized_path(repo_root) {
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

pub(crate) fn apply_active_workspace_control_plane_permission_friction(
    workspace_root: &Path,
) -> Result<()> {
    #[cfg(unix)]
    {
        ensure_directory(&workspace_control_plane_kimura_dir(workspace_root))?;
        set_tree_mode(
            &workspace_control_plane_kimura_dir(workspace_root),
            0o555,
            0o444,
        )?;
        set_tree_mode(
            &workspace_control_plane_jj_dir(workspace_root),
            0o555,
            0o444,
        )?;
        set_tree_mode(&workspace_jj_working_copy_dir(workspace_root), 0o755, 0o644)?;
    }
    Ok(())
}

fn clear_active_workspace_control_plane_permission_friction(workspace_root: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        set_tree_mode(
            &workspace_control_plane_kimura_dir(workspace_root),
            0o755,
            0o644,
        )?;
        set_tree_mode(
            &workspace_control_plane_jj_dir(workspace_root),
            0o755,
            0o644,
        )?;
        set_tree_mode(&workspace_jj_working_copy_dir(workspace_root), 0o755, 0o644)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock drift")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("kimura-{name}-{unique}"));
        fs::create_dir_all(&path).expect("create temp dir");
        path
    }

    #[test]
    fn acquire_repo_control_plane_write_lock_reaps_stale_owner() {
        let repo_root = temp_dir("repo-control-plane-lock");
        let lock_dir = repo_control_plane_lock_dir(&repo_root);
        fs::create_dir_all(&lock_dir).expect("lock dir");
        fs::write(
            repo_control_plane_lock_owner_path(&lock_dir),
            "pid=999999\nstarted_at=1\n",
        )
        .expect("owner file");
        let guard = acquire_repo_control_plane_write_lock(&repo_root).expect("lock");
        assert!(guard.lock_dir.exists());
    }
}
