use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use crate::config::load_repo_config;
use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::{CancelResult, KimuraConfig, TaskFile, TaskStatus};
use crate::task_runtime::clear_task_runtime_bindings_for_cancel;
use crate::task_store::{
    archive_task_file, archived_tasks_dir, delete_task_file, load_task_or_archived,
    parse_task_file, resolve_task_path, task_has_execution_history,
};
use crate::task_workspace::cleanup_managed_workspace;

pub(crate) fn fork_family_root_id(repo_root: &Path, task_id: &str) -> Result<String> {
    let mut current_id = task_id.to_string();
    let mut seen = BTreeSet::new();
    loop {
        if !seen.insert(current_id.clone()) {
            return Ok(current_id);
        }
        let task = match load_task_or_archived(repo_root, &current_id) {
            Ok(task) => task,
            Err(KimuraError::TaskState(TaskStateError::NotFound { .. })) => return Ok(current_id),
            Err(error) => return Err(error),
        };
        if task.forked_from_task.trim().is_empty() {
            return Ok(task.id);
        }
        current_id = task.forked_from_task;
    }
}

fn load_live_tasks(tasks_dir: &Path) -> Result<Vec<TaskFile>> {
    let mut tasks = Vec::new();
    for entry in fs::read_dir(tasks_dir).map_err(|source| KimuraError::Io {
        context: format!("reading {}", tasks_dir.display()),
        source,
    })? {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("reading {}", tasks_dir.display()),
            source,
        })?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        tasks.push(parse_task_file(&path)?);
    }
    Ok(tasks)
}

fn load_archived_tasks(tasks_dir: &Path) -> Result<Vec<TaskFile>> {
    let archive_dir = archived_tasks_dir(tasks_dir);
    if !archive_dir.exists() {
        return Ok(Vec::new());
    }

    let mut tasks = Vec::new();
    for entry in fs::read_dir(&archive_dir).map_err(|source| KimuraError::Io {
        context: format!("reading {}", archive_dir.display()),
        source,
    })? {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("reading {}", archive_dir.display()),
            source,
        })?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        tasks.push(parse_task_file(&path)?);
    }
    Ok(tasks)
}

fn fork_descendant_task_ids(tasks_dir: &Path, source_task_id: &str) -> Result<Vec<String>> {
    let mut task_ids = load_live_tasks(tasks_dir)?
        .into_iter()
        .chain(load_archived_tasks(tasks_dir)?)
        .filter(|task| task.forked_from_task == source_task_id)
        .map(|task| task.id)
        .collect::<Vec<_>>();
    task_ids.sort();
    task_ids.dedup();
    Ok(task_ids)
}

pub(crate) fn load_descendant_tasks(repo_root: &Path, task_id: &str) -> Result<Vec<TaskFile>> {
    let config = load_repo_config(repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let tasks = load_live_tasks(&tasks_dir)?;
    let mut children_by_parent: HashMap<String, Vec<TaskFile>> = HashMap::new();
    for task in tasks {
        if !task.parent_task.is_empty() {
            children_by_parent
                .entry(task.parent_task.clone())
                .or_default()
                .push(task);
        }
    }
    for children in children_by_parent.values_mut() {
        children.sort_by(|left, right| left.id.cmp(&right.id));
    }

    fn collect(
        parent_id: &str,
        children_by_parent: &HashMap<String, Vec<TaskFile>>,
        output: &mut Vec<TaskFile>,
    ) {
        if let Some(children) = children_by_parent.get(parent_id) {
            for child in children {
                output.push(child.clone());
                collect(&child.id, children_by_parent, output);
            }
        }
    }

    let mut descendants = Vec::new();
    collect(task_id, &children_by_parent, &mut descendants);
    Ok(descendants)
}

pub(crate) fn load_rolled_up_descendant_tasks(
    repo_root: &Path,
    task_id: &str,
) -> Result<Vec<TaskFile>> {
    let config = load_repo_config(repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let tasks = load_archived_tasks(&tasks_dir)?;
    let mut children_by_parent: HashMap<String, Vec<TaskFile>> = HashMap::new();
    for task in tasks {
        if task.status != TaskStatus::RolledUp || task.parent_task.is_empty() {
            continue;
        }
        children_by_parent
            .entry(task.parent_task.clone())
            .or_default()
            .push(task);
    }
    for children in children_by_parent.values_mut() {
        children.sort_by(|left, right| left.id.cmp(&right.id));
    }

    fn collect(
        parent_id: &str,
        children_by_parent: &HashMap<String, Vec<TaskFile>>,
        output: &mut Vec<TaskFile>,
    ) {
        if let Some(children) = children_by_parent.get(parent_id) {
            for child in children {
                output.push(child.clone());
                collect(&child.id, children_by_parent, output);
            }
        }
    }

    let mut descendants = Vec::new();
    collect(task_id, &children_by_parent, &mut descendants);
    Ok(descendants)
}

fn live_descendant_task_ids(tasks_dir: &Path, task_id: &str) -> Result<Vec<String>> {
    let tasks = load_live_tasks(tasks_dir)?;
    let mut children_by_parent: HashMap<String, Vec<String>> = HashMap::new();
    let mut task_by_id: HashMap<String, TaskFile> = HashMap::new();

    for task in tasks {
        if !task.parent_task.is_empty() {
            children_by_parent
                .entry(task.parent_task.clone())
                .or_default()
                .push(task.id.clone());
        }
        task_by_id.insert(task.id.clone(), task);
    }

    let mut stack = children_by_parent.remove(task_id).unwrap_or_default();
    let mut descendants = BTreeSet::new();
    while let Some(child_id) = stack.pop() {
        if task_by_id.contains_key(&child_id) {
            descendants.insert(child_id.clone());
        }
        if let Some(children) = children_by_parent.remove(&child_id) {
            stack.extend(children);
        }
    }

    Ok(descendants.into_iter().collect())
}

fn descendant_task_ids_postorder(tasks_dir: &Path, task_id: &str) -> Result<Vec<String>> {
    let tasks = load_live_tasks(tasks_dir)?;
    let mut children_by_parent: HashMap<String, Vec<String>> = HashMap::new();
    for task in tasks {
        if !task.parent_task.is_empty() {
            children_by_parent
                .entry(task.parent_task.clone())
                .or_default()
                .push(task.id.clone());
        }
    }
    for children in children_by_parent.values_mut() {
        children.sort();
    }

    fn walk(
        parent_id: &str,
        children_by_parent: &HashMap<String, Vec<String>>,
        ordered: &mut Vec<String>,
    ) {
        if let Some(children) = children_by_parent.get(parent_id) {
            for child_id in children {
                walk(child_id, children_by_parent, ordered);
                ordered.push(child_id.clone());
            }
        }
    }

    let mut ordered = Vec::new();
    walk(task_id, &children_by_parent, &mut ordered);
    Ok(ordered)
}

fn cancel_single_task(
    repo_root: &Path,
    tasks_dir: &Path,
    task_id: &str,
    no_archive: bool,
    force: bool,
    force_archive: bool,
) -> Result<CancelResult> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let fork_descendants = fork_descendant_task_ids(tasks_dir, &task.id)?;
    if no_archive && !force && !fork_descendants.is_empty() {
        return Err(TaskStateError::ForkSourceNoArchiveRequiresForce {
            task_id: task.id.clone(),
        }
        .into());
    }
    let cleared_workspaces = clear_task_runtime_bindings_for_cancel(repo_root, &task.id, force)?;
    for workspace_name in &cleared_workspaces {
        cleanup_managed_workspace(repo_root, workspace_name)?;
    }

    let has_history = task_has_execution_history(&task);
    let deleted = no_archive || (!has_history && !force_archive);
    let archive_path = if deleted {
        delete_task_file(&task_path)?;
        None
    } else {
        Some(archive_task_file(tasks_dir, &mut task)?)
    };

    Ok(CancelResult {
        task_id: task.id.clone(),
        deleted,
        archived: archive_path.is_some(),
        task_path,
        archive_path,
        cleared_workspaces,
        cascaded_task_ids: Vec::new(),
    })
}

pub(crate) fn cancel_task(
    repo_root: &Path,
    config: &KimuraConfig,
    task_id: &str,
    no_archive: bool,
    force: bool,
) -> Result<CancelResult> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let cascaded_task_ids = descendant_task_ids_postorder(&tasks_dir, task_id)?;
    let mut descendant_archived = false;
    for descendant_id in &cascaded_task_ids {
        let descendant_result = cancel_single_task(
            repo_root,
            &tasks_dir,
            descendant_id,
            no_archive,
            force,
            false,
        )?;
        descendant_archived |= descendant_result.archived;
    }

    let mut result = cancel_single_task(
        repo_root,
        &tasks_dir,
        task_id,
        no_archive,
        force,
        descendant_archived,
    )?;
    result.cascaded_task_ids = cascaded_task_ids;
    Ok(result)
}

pub(crate) fn ensure_no_live_descendants(
    repo_root: &Path,
    config: &KimuraConfig,
    task_id: &str,
) -> Result<()> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let live_descendants = live_descendant_task_ids(&tasks_dir, task_id)?;
    if !live_descendants.is_empty() {
        return Err(TaskStateError::LiveDescendants {
            task_id: task_id.to_string(),
            descendant_ids: live_descendants.join(", "),
        }
        .into());
    }
    Ok(())
}
