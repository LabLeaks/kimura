use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::error::{Result, TaskStateError, TjjError};
use crate::model::{
    ArchivedTryState, LocalMode, LocalRuntimeState, LocalStatusResult, TryArchiveResult,
};
use crate::vcs::{
    git_apply_patch, jj_diff_git_paths, jj_diff_name_only, jj_restore_paths_from_revision,
};
use crate::workspace::{read_workspace_task_id, workspace_state_path};

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

fn local_runtime_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".tjj").join("runtime").join("local")
}

fn tries_runtime_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".tjj").join("runtime").join("tries")
}

pub fn local_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    local_runtime_dir(repo_root).join(format!("{workspace_name}.toml"))
}

fn task_tries_dir(repo_root: &Path, task_id: &str) -> PathBuf {
    tries_runtime_dir(repo_root).join(task_id)
}

fn archived_try_metadata_path(repo_root: &Path, task_id: &str, try_id: &str) -> PathBuf {
    task_tries_dir(repo_root, task_id).join(format!("{try_id}.toml"))
}

fn archived_try_patch_path(repo_root: &Path, task_id: &str, try_id: &str) -> PathBuf {
    task_tries_dir(repo_root, task_id).join(format!("{try_id}.patch"))
}

fn should_preserve_runtime_path(path: &str) -> bool {
    path == ".tjj/runtime" || path.starts_with(".tjj/runtime/")
}

fn restorable_paths_from_origin(repo_root: &Path, origin_commit_id: &str) -> Result<Vec<String>> {
    Ok(jj_diff_name_only(repo_root, origin_commit_id, "@")?
        .into_iter()
        .filter(|path| !should_preserve_runtime_path(path))
        .collect())
}

fn reset_paths_to_origin(repo_root: &Path, origin_commit_id: &str) -> Result<()> {
    let paths = restorable_paths_from_origin(repo_root, origin_commit_id)?;
    jj_restore_paths_from_revision(repo_root, origin_commit_id, &paths)
}

fn normalize_patch_text(mut patch: String) -> String {
    if !patch.is_empty() && !patch.ends_with('\n') {
        patch.push('\n');
    }
    patch
}

fn ensure_local_runtime_dir(repo_root: &Path) -> Result<()> {
    let path = local_runtime_dir(repo_root);
    fs::create_dir_all(&path).map_err(|source| TjjError::Io {
        context: format!("creating {}", path.display()),
        source,
    })
}

fn ensure_task_tries_dir(repo_root: &Path, task_id: &str) -> Result<PathBuf> {
    let path = task_tries_dir(repo_root, task_id);
    fs::create_dir_all(&path).map_err(|source| TjjError::Io {
        context: format!("creating {}", path.display()),
        source,
    })?;
    Ok(path)
}

pub fn load_local_state(path: &Path) -> Result<Option<LocalRuntimeState>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path).map_err(|source| TjjError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let state = toml::from_str(&raw).map_err(|source| TjjError::TomlParse {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(Some(state))
}

pub fn write_local_state(path: &Path, state: &LocalRuntimeState) -> Result<()> {
    let rendered = toml::to_string(state).map_err(|source| TjjError::TomlSerialize {
        context: format!("local state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| TjjError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

pub fn clear_local_state(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| TjjError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn inspect_local_state(repo_root: &Path, workspace_name: &str) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name);
    Ok(LocalStatusResult {
        workspace: workspace_name.to_string(),
        state_path: state_path.clone(),
        active_task_id: read_workspace_task_id(&workspace_state_path(repo_root, workspace_name)),
        state: load_local_state(&state_path)?,
    })
}

pub fn start_do_state(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    description: &str,
) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name);
    let state = LocalRuntimeState {
        workspace: workspace_name.to_string(),
        task_id: task_id.to_string(),
        mode: LocalMode::Do,
        description: description.trim().to_string(),
        started_at: now_rfc3339(),
        try_origin_commit_id: String::new(),
    };
    write_local_state(&state_path, &state)?;
    inspect_local_state(repo_root, workspace_name)
}

pub fn start_try_state(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    description: &str,
    origin_commit_id: &str,
) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name);
    let state = LocalRuntimeState {
        workspace: workspace_name.to_string(),
        task_id: task_id.to_string(),
        mode: LocalMode::Try,
        description: description.trim().to_string(),
        started_at: now_rfc3339(),
        try_origin_commit_id: origin_commit_id.to_string(),
    };
    write_local_state(&state_path, &state)?;
    inspect_local_state(repo_root, workspace_name)
}

pub fn clear_local_runtime(repo_root: &Path, workspace_name: &str) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    clear_local_state(&local_state_path(repo_root, workspace_name))?;
    inspect_local_state(repo_root, workspace_name)
}

fn next_try_id(repo_root: &Path, task_id: &str) -> Result<String> {
    let tries_dir = ensure_task_tries_dir(repo_root, task_id)?;
    let mut highest = 0usize;
    let entries = fs::read_dir(&tries_dir).map_err(|source| TjjError::Io {
        context: format!("reading {}", tries_dir.display()),
        source,
    })?;
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(|value| value.to_string()) else {
            continue;
        };
        if !name.ends_with(".toml") {
            continue;
        }
        let stem = name.trim_end_matches(".toml");
        if let Ok(value) = stem.parse::<usize>() {
            highest = highest.max(value);
        }
    }
    Ok((highest + 1).to_string())
}

pub fn archive_active_try(repo_root: &Path, state: &LocalRuntimeState) -> Result<TryArchiveResult> {
    if state.mode != LocalMode::Try {
        return Err(TaskStateError::NoActiveTry {
            workspace: state.workspace.clone(),
        }
        .into());
    }

    let try_id = next_try_id(repo_root, &state.task_id)?;
    let metadata_path = archived_try_metadata_path(repo_root, &state.task_id, &try_id);
    let patch_path = archived_try_patch_path(repo_root, &state.task_id, &try_id);
    let restorable_paths = restorable_paths_from_origin(repo_root, &state.try_origin_commit_id)?;
    let patch = normalize_patch_text(jj_diff_git_paths(
        repo_root,
        &state.try_origin_commit_id,
        "@",
        &restorable_paths,
    )?);
    fs::write(&patch_path, patch).map_err(|source| TjjError::Io {
        context: format!("writing {}", patch_path.display()),
        source,
    })?;

    let metadata = ArchivedTryState {
        id: try_id.clone(),
        task_id: state.task_id.clone(),
        workspace: state.workspace.clone(),
        description: state.description.clone(),
        origin_commit_id: state.try_origin_commit_id.clone(),
        created_at: now_rfc3339(),
        patch_file: patch_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_string(),
    };
    let rendered = toml::to_string(&metadata).map_err(|source| TjjError::TomlSerialize {
        context: format!("archived try {}", metadata_path.display()),
        source,
    })?;
    fs::write(&metadata_path, rendered).map_err(|source| TjjError::Io {
        context: format!("writing {}", metadata_path.display()),
        source,
    })?;

    Ok(TryArchiveResult {
        try_id,
        metadata_path,
        patch_path,
    })
}

pub fn restore_try_origin(repo_root: &Path, state: &LocalRuntimeState) -> Result<()> {
    if state.try_origin_commit_id.trim().is_empty() {
        return Ok(());
    }
    reset_paths_to_origin(repo_root, &state.try_origin_commit_id)
}

pub fn load_archived_try(repo_root: &Path, task_id: &str, try_id: &str) -> Result<ArchivedTryState> {
    let metadata_path = archived_try_metadata_path(repo_root, task_id, try_id);
    if !metadata_path.exists() {
        return Err(TaskStateError::ArchivedTryNotFound {
            try_id: try_id.to_string(),
        }
        .into());
    }
    let raw = fs::read_to_string(&metadata_path).map_err(|source| TjjError::Io {
        context: format!("reading {}", metadata_path.display()),
        source,
    })?;
    toml::from_str(&raw).map_err(|source| TjjError::TomlParse {
        path: metadata_path,
        source,
    })
}

pub fn promote_archived_try(repo_root: &Path, archived: &ArchivedTryState) -> Result<()> {
    reset_paths_to_origin(repo_root, &archived.origin_commit_id)?;
    let patch_path = task_tries_dir(repo_root, &archived.task_id).join(&archived.patch_file);
    let patch = fs::read_to_string(&patch_path).map_err(|source| TjjError::Io {
        context: format!("reading {}", patch_path.display()),
        source,
    })?;
    if patch.trim().is_empty() {
        return Ok(());
    }
    git_apply_patch(repo_root, &patch_path)
}
