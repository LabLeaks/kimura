/**
@module KIMURA.DOMAIN.TASK_GRAPH
Answers lineage and dependency questions without owning workflow mutation, keeping graph queries separate from task lifecycle actions.
*/
// @fileimplements KIMURA.DOMAIN.TASK_GRAPH
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use crate::config::load_repo_config;
use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::{KimuraConfig, TaskFile, TaskStatus};
use crate::task_ids::archived_tasks_dir;
use crate::task_store::{load_task_or_archived, parse_task_file_without_status_promotion};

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
        tasks.push(parse_task_file_without_status_promotion(&path)?);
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
        tasks.push(parse_task_file_without_status_promotion(&path)?);
    }
    Ok(tasks)
}

pub(crate) fn load_fork_descendant_task_ids(
    tasks_dir: &Path,
    source_task_id: &str,
) -> Result<Vec<String>> {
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
        visiting: &mut BTreeSet<String>,
        output: &mut Vec<TaskFile>,
    ) -> Result<()> {
        if !visiting.insert(parent_id.to_string()) {
            return Err(KimuraError::ConfigShape(format!(
                "cycle detected in live task descendants at {parent_id}"
            )));
        }
        if let Some(children) = children_by_parent.get(parent_id) {
            for child in children {
                output.push(child.clone());
                collect(&child.id, children_by_parent, visiting, output)?;
            }
        }
        visiting.remove(parent_id);
        Ok(())
    }

    let mut descendants = Vec::new();
    collect(
        task_id,
        &children_by_parent,
        &mut BTreeSet::new(),
        &mut descendants,
    )?;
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
        visiting: &mut BTreeSet<String>,
        output: &mut Vec<TaskFile>,
    ) -> Result<()> {
        if !visiting.insert(parent_id.to_string()) {
            return Err(KimuraError::ConfigShape(format!(
                "cycle detected in rolled-up task descendants at {parent_id}"
            )));
        }
        if let Some(children) = children_by_parent.get(parent_id) {
            for child in children {
                output.push(child.clone());
                collect(&child.id, children_by_parent, visiting, output)?;
            }
        }
        visiting.remove(parent_id);
        Ok(())
    }

    let mut descendants = Vec::new();
    collect(
        task_id,
        &children_by_parent,
        &mut BTreeSet::new(),
        &mut descendants,
    )?;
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
        if !descendants.insert(child_id.clone()) {
            return Err(KimuraError::ConfigShape(format!(
                "cycle detected in live task descendants at {child_id}"
            )));
        }
        if let Some(children) = children_by_parent.remove(&child_id) {
            stack.extend(children);
        }
    }

    Ok(descendants.into_iter().collect())
}

pub(crate) fn descendant_task_ids_postorder(
    tasks_dir: &Path,
    task_id: &str,
) -> Result<Vec<String>> {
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
        visiting: &mut BTreeSet<String>,
        ordered: &mut Vec<String>,
    ) -> Result<()> {
        if !visiting.insert(parent_id.to_string()) {
            return Err(KimuraError::ConfigShape(format!(
                "cycle detected in task descendant order at {parent_id}"
            )));
        }
        if let Some(children) = children_by_parent.get(parent_id) {
            for child_id in children {
                walk(child_id, children_by_parent, visiting, ordered)?;
                ordered.push(child_id.clone());
            }
        }
        visiting.remove(parent_id);
        Ok(())
    }

    let mut ordered = Vec::new();
    walk(
        task_id,
        &children_by_parent,
        &mut BTreeSet::new(),
        &mut ordered,
    )?;
    Ok(ordered)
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
