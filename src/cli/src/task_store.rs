/**
@module KIMURA.SUBSTRATE.TASK_STORE
Reads and writes task files while validating immutable contract digests, but deliberately does not own workflow policy or lifecycle decisions.
*/
// @fileimplements KIMURA.SUBSTRATE.TASK_STORE
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::config::load_repo_config;
use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::TaskFile;
use crate::task_ids::archived_tasks_dir;
use crate::wire::TaskFileDto;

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
