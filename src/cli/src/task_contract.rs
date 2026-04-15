/**
@module KIMURA.DOMAIN
Owns durable task meaning and lineage where state-machine machinery would add accidental complexity instead of clarity.
*/
// @implements KIMURA.DOMAIN
/**
@module KIMURA.DOMAIN.TASK_CONTRACT
Defines immutable task intent and template-derived contract data so task meaning stays stable as runtime state evolves.
*/
// @implements KIMURA.DOMAIN.TASK_CONTRACT
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{KimuraError, Result};
use crate::model::{
    AcceptanceStatus, CheckState, CloseoutState, JjBinding, KimuraConfig, RedoableUndoneDoState,
    TaskFile, TaskStatus,
};
use crate::task_ids::next_task_id;
use crate::task_store::{load_task, parse_task_file, write_task_file};
use crate::template::{default_template_path, resolve_template_ref};

#[derive(Debug, Clone)]
pub struct CreateTaskRequest {
    pub title: String,
    pub parent_task: String,
    pub template_ref: Option<String>,
}

fn merge_unique_strings(target: &mut Vec<String>, source: &[String]) {
    for item in source {
        if !target.iter().any(|existing| existing == item) {
            target.push(item.clone());
        }
    }
}

fn inherit_parent_context(task: &mut TaskFile, parent: &TaskFile) {
    merge_unique_strings(&mut task.context.refs, &parent.context.refs);
    merge_unique_strings(&mut task.context.guidance, &parent.context.guidance);
}

fn create_task_file(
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
        context: crate::task_types::TaskContext {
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

pub fn fork_task_contract_copy(source: &TaskFile, path: PathBuf, task_id: String) -> TaskFile {
    let mut task = TaskFile {
        path,
        id: task_id,
        contract_digest: String::new(),
        forked_from_task: source.id.clone(),
        has_forks: false,
        title: source.title.clone(),
        status: TaskStatus::Planned,
        parent_task: source.parent_task.clone(),
        depends_on: source.depends_on.clone(),
        description: source.description.clone(),
        planned_work: source.planned_work.clone(),
        context: source.context.clone(),
        jj: JjBinding::default(),
        do_history: Vec::new(),
        redoable_undone_do: RedoableUndoneDoState::default(),
        archived_tries: Vec::new(),
        check: CheckState::default(),
        closeout: CloseoutState::default(),
        acceptance: source.acceptance.clone(),
    };
    for item in &mut task.acceptance {
        item.status = AcceptanceStatus::Pending;
    }
    task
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

pub fn create_task(
    repo_root: &Path,
    config: &KimuraConfig,
    request: &CreateTaskRequest,
) -> Result<TaskFile> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    fs::create_dir_all(&tasks_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", tasks_dir.display()),
        source,
    })?;

    let task_id = next_task_id(repo_root, &tasks_dir)?;
    let task_path = tasks_dir.join(format!("{task_id}.toml"));
    let mut task = create_task_file(
        task_path.clone(),
        task_id,
        request.title.clone(),
        request.parent_task.clone(),
        config,
    );

    let default_template = default_template_path(repo_root, config);
    if default_template.exists() {
        let template = parse_task_file(&default_template)?;
        apply_template(&mut task, &template);
    }
    if let Some(template_ref) = &request.template_ref {
        let path = resolve_template_ref(repo_root, config, template_ref);
        if path != default_template {
            let template = parse_task_file(&path)?;
            apply_template(&mut task, &template);
        }
    }

    if !request.parent_task.trim().is_empty() {
        let parent = load_task(repo_root, &request.parent_task)?;
        inherit_parent_context(&mut task, &parent);
    }

    write_task_file(&task)?;
    Ok(task)
}
