use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use sha2::{Digest, Sha256};

use crate::config::load_repo_config;
use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::{
    CheckState, CloseoutState, JjBinding, KimuraConfig, RedoableUndoneDoState, TaskContext,
    TaskFile, TaskStatus,
};
use crate::task_runtime::clear_task_runtime_bindings;
use crate::task_workspace::cleanup_managed_workspace;
use crate::wire::{TaskFileDto, TaskIdStateDto};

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

fn task_contract_digest(task: &TaskFile) -> Result<String> {
    let payload = serde_json::to_vec(&serde_json::json!({
        "id": task.id,
        "title": task.title,
        "parent_task": task.parent_task,
        "depends_on": task.depends_on,
        "description": task.description,
        "planned_work": task.planned_work,
        "context_refs": task.context.refs,
        "context_guidance": task.context.guidance,
        "acceptance_contract": task.acceptance.iter().map(|item| serde_json::json!({
            "id": item.id,
            "item_type": item.item_type,
            "description": item.description,
            "command": item.command,
            "reviewer_profile": item.reviewer_profile,
        })).collect::<Vec<_>>(),
    }))
    .map_err(|source| KimuraError::JsonSerialize {
        context: format!("task contract {}", task.id),
        source,
    })?;
    Ok(hex::encode(Sha256::digest(payload)))
}

fn validate_task_contract_digest(task: &TaskFile) -> Result<()> {
    if task.id.trim().is_empty() {
        return Ok(());
    }
    if task.contract_digest.trim().is_empty() {
        return Err(TaskStateError::TaskContractMutated {
            task_id: task.id.clone(),
        }
        .into());
    }
    let computed = task_contract_digest(task)?;
    if task.contract_digest != computed {
        return Err(TaskStateError::TaskContractMutated {
            task_id: task.id.clone(),
        }
        .into());
    }
    Ok(())
}

fn stamp_or_validate_task_contract_digest(task: &mut TaskFile) -> Result<()> {
    if task.id.trim().is_empty() {
        return Ok(());
    }
    if task.contract_digest.trim().is_empty() {
        task.contract_digest = task_contract_digest(task)?;
        return Ok(());
    }
    validate_task_contract_digest(task)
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

pub(crate) fn create_task_file(
    task_path: PathBuf,
    task_id: String,
    title: String,
    parent_task: String,
    config: &KimuraConfig,
) -> TaskFile {
    TaskFile {
        path: task_path,
        id: task_id,
        contract_digest: String::new(),
        forked_from_task: String::new(),
        has_forks: false,
        title,
        status: TaskStatus::Planned,
        parent_task,
        depends_on: Vec::new(),
        description: String::new(),
        planned_work: Vec::new(),
        context: TaskContext {
            refs: config.canonical_refs.clone(),
            guidance: Vec::new(),
        },
        jj: JjBinding::default(),
        do_history: Vec::new(),
        redoable_undone_do: RedoableUndoneDoState::default(),
        archived_tries: Vec::new(),
        check: CheckState::default(),
        acceptance: Vec::new(),
        closeout: CloseoutState::default(),
    }
}

pub(crate) fn resolve_task_path(repo_root: &Path, task_id: &str) -> Result<PathBuf> {
    let config = load_repo_config(repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    find_task_path_by_id(&tasks_dir, task_id)
}

pub(crate) fn load_task(repo_root: &Path, task_id: &str) -> Result<TaskFile> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    parse_task_file(&task_path)
}

pub(crate) fn load_archived_task(repo_root: &Path, task_id: &str) -> Result<TaskFile> {
    let config = load_repo_config(repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let archive_dir = archived_tasks_dir(&tasks_dir);
    let task_path = find_task_path_by_id(&archive_dir, task_id)?;
    parse_task_file(&task_path)
}

pub(crate) fn load_task_or_archived(repo_root: &Path, task_id: &str) -> Result<TaskFile> {
    match load_task(repo_root, task_id) {
        Ok(task) => Ok(task),
        Err(KimuraError::TaskState(TaskStateError::NotFound { .. })) => {
            load_archived_task(repo_root, task_id)
        }
        Err(error) => Err(error),
    }
}

pub(crate) fn task_has_execution_history(task: &TaskFile) -> bool {
    !task.jj.change_id.is_empty()
        || !task.jj.workspace.is_empty()
        || task.has_forks
        || !task.do_history.is_empty()
        || !task.archived_tries.is_empty()
        || !task.closeout.accepted_at.is_empty()
        || !task.closeout.archived_at.is_empty()
        || !task.closeout.canceled_at.is_empty()
}

pub(crate) fn archive_task_file(tasks_dir: &Path, task: &mut TaskFile) -> Result<PathBuf> {
    let archive_dir = archived_tasks_dir(tasks_dir);
    fs::create_dir_all(&archive_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", archive_dir.display()),
        source,
    })?;

    let original_path = task.path.clone();
    task.status = TaskStatus::Canceled;
    task.closeout.canceled_at = Utc::now().to_rfc3339();
    task.closeout.archived_at = task.closeout.canceled_at.clone();

    let archive_path = archive_dir.join(format!("{}.toml", task.id));
    task.path = archive_path.clone();
    write_task_file(task)?;
    delete_task_file(&original_path)?;
    Ok(archive_path)
}

pub(crate) fn archive_task_for_rollup(
    repo_root: &Path,
    tasks_dir: &Path,
    task_id: &str,
    rollup_id: &str,
) -> Result<PathBuf> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    clear_task_runtime_bindings(repo_root, &task.id)?;
    if !task.jj.workspace.trim().is_empty() {
        cleanup_managed_workspace(repo_root, &task.jj.workspace)?;
    }

    let archive_dir = archived_tasks_dir(tasks_dir);
    fs::create_dir_all(&archive_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", archive_dir.display()),
        source,
    })?;

    let archived_at = Utc::now().to_rfc3339();
    let original_path = task.path.clone();
    task.status = TaskStatus::RolledUp;
    task.closeout.archived_at = archived_at.clone();
    task.closeout.rolled_up_at = archived_at;
    task.closeout.rollup_id = rollup_id.to_string();

    let archive_path = archive_dir.join(format!("{}.toml", task.id));
    task.path = archive_path.clone();
    write_task_file(&task)?;
    delete_task_file(&original_path)?;
    Ok(archive_path)
}

pub(crate) fn delete_task_file(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub(crate) fn parse_task_file(path: &Path) -> Result<TaskFile> {
    let raw = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let dto = toml::from_str::<TaskFileDto>(&raw).map_err(|source| KimuraError::TomlParse {
        path: path.to_path_buf(),
        source,
    })?;
    let task = dto.into_domain(path.to_path_buf());
    validate_task_contract_digest(&task)?;
    Ok(task)
}

pub(crate) fn find_task_path_by_id(tasks_dir: &Path, task_id: &str) -> Result<PathBuf> {
    let direct_path = tasks_dir.join(format!("{task_id}.toml"));
    if direct_path.exists() {
        return Ok(direct_path);
    }

    let mut matches = fs::read_dir(tasks_dir)
        .map_err(|source| KimuraError::Io {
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

pub(crate) fn write_task_file(task: &TaskFile) -> Result<()> {
    let mut task = task.clone();
    stamp_or_validate_task_contract_digest(&mut task)?;
    let dto = TaskFileDto::from(&task);
    let rendered = toml::to_string(&dto).map_err(|source| KimuraError::TomlSerialize {
        context: format!("task file {}", task.path.display()),
        source,
    })?;
    fs::write(&task.path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", task.path.display()),
        source,
    })
}
