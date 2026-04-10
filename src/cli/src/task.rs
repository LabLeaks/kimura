use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::error::{Result, TaskStateError, TjjError};
use crate::model::{CloseoutState, JjBinding, TaskContext, TaskFile, TjjConfig};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct TaskIdState {
    next_id: usize,
}

fn task_id_runtime_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".tjj").join("runtime").join("ids")
}

fn task_id_state_path(repo_root: &Path) -> PathBuf {
    task_id_runtime_dir(repo_root).join("task.toml")
}

fn ensure_task_id_runtime_dir(repo_root: &Path) -> Result<()> {
    let path = task_id_runtime_dir(repo_root);
    fs::create_dir_all(&path).map_err(|source| TjjError::Io {
        context: format!("creating {}", path.display()),
        source,
    })
}

fn scan_highest_task_id(dir: &Path) -> Result<usize> {
    let mut highest = 0usize;
    let entries = fs::read_dir(dir).map_err(|source| TjjError::Io {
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

fn archived_tasks_dir(tasks_dir: &Path) -> PathBuf {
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

pub fn next_task_id(repo_root: &Path, tasks_dir: &Path) -> Result<String> {
    ensure_task_id_runtime_dir(repo_root)?;
    let state_path = task_id_state_path(repo_root);
    let mut state = if state_path.exists() {
        let raw = fs::read_to_string(&state_path).map_err(|source| TjjError::Io {
            context: format!("reading {}", state_path.display()),
            source,
        })?;
        toml::from_str::<TaskIdState>(&raw).map_err(|source| TjjError::TomlParse {
            path: state_path.clone(),
            source,
        })?
    } else {
        TaskIdState {
            next_id: bootstrap_next_task_id(tasks_dir)?,
        }
    };

    if state.next_id == 0 {
        state.next_id = bootstrap_next_task_id(tasks_dir)?;
    }

    let task_id = state.next_id.to_string();
    state.next_id += 1;
    let rendered = toml::to_string(&state).map_err(|source| TjjError::TomlSerialize {
        context: format!("task id state {}", state_path.display()),
        source,
    })?;
    fs::write(&state_path, rendered).map_err(|source| TjjError::Io {
        context: format!("writing {}", state_path.display()),
        source,
    })?;
    Ok(task_id)
}

pub fn create_task_file(
    task_path: PathBuf,
    task_id: String,
    title: String,
    parent_task: String,
    config: &TjjConfig,
) -> TaskFile {
    TaskFile {
        path: task_path,
        id: task_id,
        title,
        status: "planned".to_string(),
        parent_task,
        depends_on: Vec::new(),
        description: String::new(),
        planned_work: Vec::new(),
        context: TaskContext {
            refs: config.canonical_refs.clone(),
            guidance: Vec::new(),
        },
        jj: JjBinding::default(),
        acceptance: Vec::new(),
        closeout: CloseoutState::default(),
    }
}

pub fn task_has_execution_history(task: &TaskFile) -> bool {
    !task.jj.change_id.is_empty()
        || !task.jj.workspace.is_empty()
        || !task.jj.bookmark.is_empty()
        || !task.closeout.closed_at.is_empty()
        || !task.closeout.archived_at.is_empty()
        || !task.closeout.canceled_at.is_empty()
}

pub fn archive_task_file(tasks_dir: &Path, task: &mut TaskFile) -> Result<PathBuf> {
    let archive_dir = archived_tasks_dir(tasks_dir);
    fs::create_dir_all(&archive_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", archive_dir.display()),
        source,
    })?;

    let original_path = task.path.clone();
    task.status = "canceled".to_string();
    task.closeout.canceled_at = Utc::now().to_rfc3339();
    task.closeout.archived_at = task.closeout.canceled_at.clone();

    let archive_path = archive_dir.join(format!("{}.toml", task.id));
    task.path = archive_path.clone();
    write_task_file(task)?;
    delete_task_file(&original_path)?;
    Ok(archive_path)
}

pub fn delete_task_file(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| TjjError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn apply_template(task: &mut TaskFile, template: &TaskFile) {
    if !template.description.is_empty() {
        task.description = template.description.clone();
    }
    if !template.planned_work.is_empty() {
        task.planned_work = template.planned_work.clone();
    }
    if !template.context.refs.is_empty() {
        task.context.refs = template.context.refs.clone();
    }
    if !template.context.guidance.is_empty() {
        task.context.guidance = template.context.guidance.clone();
    }
    if !template.acceptance.is_empty() {
        task.acceptance = template.acceptance.clone();
    }
}

pub fn parse_task_file(path: &Path) -> Result<TaskFile> {
    let raw = fs::read_to_string(path).map_err(|source| TjjError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let mut task: TaskFile = toml::from_str(&raw).map_err(|source| TjjError::TomlParse {
        path: path.to_path_buf(),
        source,
    })?;
    task.path = path.to_path_buf();
    Ok(task)
}

pub fn find_task_path_by_id(tasks_dir: &Path, task_id: &str) -> Result<PathBuf> {
    let direct_path = tasks_dir.join(format!("{task_id}.toml"));
    if direct_path.exists() {
        return Ok(direct_path);
    }

    let mut matches = fs::read_dir(tasks_dir)
        .map_err(|source| TjjError::Io {
            context: format!("reading {}", tasks_dir.display()),
            source,
        })?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            if name == format!("{task_id}.toml")
                || (name.starts_with(&format!("{task_id}-")) && name.ends_with(".toml"))
            {
                Some(path)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    matches.sort();
    if matches.is_empty() {
        Err(TaskStateError::NotFound {
            task_id: task_id.to_string(),
        }
        .into())
    } else if matches.len() > 1 {
        Err(TaskStateError::DuplicateId {
            task_id: task_id.to_string(),
        }
        .into())
    } else {
        Ok(matches.remove(0))
    }
}

pub fn write_task_file(task: &TaskFile) -> Result<()> {
    let rendered = toml::to_string(task).map_err(|source| TjjError::TomlSerialize {
        context: format!("task file {}", task.path.display()),
        source,
    })?;
    fs::write(&task.path, rendered).map_err(|source| TjjError::Io {
        context: format!("writing {}", task.path.display()),
        source,
    })
}
