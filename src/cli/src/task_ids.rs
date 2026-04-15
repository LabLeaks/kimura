/**
@module KIMURA.SUBSTRATE.TASK_IDS
Allocates task ids and persists task-id sequencing beneath task contract creation and archival flows.
*/
// @fileimplements KIMURA.SUBSTRATE.TASK_IDS
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{KimuraError, Result};
use crate::wire::TaskIdStateDto;

fn task_id_runtime_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("runtime").join("ids")
}

fn task_id_state_path(repo_root: &Path) -> PathBuf {
    task_id_runtime_dir(repo_root).join("task.toml")
}

fn ensure_task_id_runtime_dir(repo_root: &Path) -> Result<()> {
    let path = task_id_runtime_dir(repo_root);
    fs::create_dir_all(&path).map_err(|source| KimuraError::Io {
        context: format!("creating {}", path.display()),
        source,
    })
}

fn scan_highest_task_id(dir: &Path) -> Result<usize> {
    let mut highest = 0usize;
    let entries = fs::read_dir(dir).map_err(|source| KimuraError::Io {
        context: format!("reading {}", dir.display()),
        source,
    })?;
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(|s| s.to_string()) else {
            continue;
        };
        if !name.ends_with(".toml") {
            continue;
        }
        let stem = name.trim_end_matches(".toml");
        let number = stem.split('-').next().unwrap_or(stem);
        if let Ok(value) = number.parse::<usize>() {
            highest = highest.max(value);
        }
    }
    Ok(highest)
}

pub(crate) fn archived_tasks_dir(tasks_dir: &Path) -> PathBuf {
    tasks_dir.join("archive")
}

fn bootstrap_next_task_id(tasks_dir: &Path) -> Result<usize> {
    let active_highest = scan_highest_task_id(tasks_dir)?;
    let archived_dir = archived_tasks_dir(tasks_dir);
    let archived_highest = if archived_dir.exists() {
        scan_highest_task_id(&archived_dir)?
    } else {
        0
    };
    Ok(active_highest.max(archived_highest) + 1)
}

pub(crate) fn next_task_id(repo_root: &Path, tasks_dir: &Path) -> Result<String> {
    ensure_task_id_runtime_dir(repo_root)?;
    let state_path = task_id_state_path(repo_root);
    let mut state = if state_path.exists() {
        let raw = fs::read_to_string(&state_path).map_err(|source| KimuraError::Io {
            context: format!("reading {}", state_path.display()),
            source,
        })?;
        toml::from_str::<TaskIdStateDto>(&raw).map_err(|source| KimuraError::TomlParse {
            path: state_path.clone(),
            source,
        })?
    } else {
        TaskIdStateDto {
            next_id: bootstrap_next_task_id(tasks_dir)?,
        }
    };

    if state.next_id == 0 {
        state.next_id = bootstrap_next_task_id(tasks_dir)?;
    }

    let task_id = state.next_id.to_string();
    state.next_id += 1;
    let rendered = toml::to_string(&state).map_err(|source| KimuraError::TomlSerialize {
        context: format!("task id state {}", state_path.display()),
        source,
    })?;
    fs::write(&state_path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", state_path.display()),
        source,
    })?;
    Ok(task_id)
}
