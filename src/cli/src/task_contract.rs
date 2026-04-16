/**
@area KIMURA.DOMAIN
Owns durable task meaning and lineage where state-machine machinery would add accidental complexity instead of clarity.
*/
/**
@module KIMURA.DOMAIN.TASK_CONTRACT
Defines task intent and template-derived contract data, with the planned direction that unstarted tasks remain editable until first start freezes the contract, so task meaning stays stable once work begins.
*/
// @fileimplements KIMURA.DOMAIN.TASK_CONTRACT
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{KimuraError, Result};
use crate::model::{
    AcceptanceStatus, CheckState, CloseoutState, JjBinding, KimuraConfig, RedoableUndoneDoState,
    TaskFile, TaskLaunchConfig, TaskStatus,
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
    let mut work = TaskLaunchConfig::default();
    if !config.default_work_preset.trim().is_empty() {
        work.preset = config.default_work_preset.clone();
    }
    if !config
        .default_work_task_environment_policy
        .trim()
        .is_empty()
    {
        work.task_environment_policy = config.default_work_task_environment_policy.clone();
    }
    let mut review = TaskLaunchConfig::default();
    if !config.default_review_preset.trim().is_empty() {
        review.preset = config.default_review_preset.clone();
    }
    if !config
        .default_review_task_environment_policy
        .trim()
        .is_empty()
    {
        review.task_environment_policy = config.default_review_task_environment_policy.clone();
    }

    TaskFile {
        path: task_path,
        id: task_id,
        contract_digest: String::new(),
        contract_frozen_at: String::new(),
        forked_from_task: String::new(),
        has_forks: false,
        title,
        status: TaskStatus::Planned,
        parent_task,
        depends_on: Vec::new(),
        description: String::new(),
        planned_work: Vec::new(),
        work,
        review,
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
        contract_frozen_at: String::new(),
        forked_from_task: source.id.clone(),
        has_forks: false,
        title: source.title.clone(),
        status: TaskStatus::Planned,
        parent_task: source.parent_task.clone(),
        depends_on: source.depends_on.clone(),
        description: source.description.clone(),
        planned_work: source.planned_work.clone(),
        work: source.work.clone(),
        review: source.review.clone(),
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

fn merge_task_launch_config(target: &mut TaskLaunchConfig, template: &TaskLaunchConfig) {
    if !template.preset.trim().is_empty() {
        target.preset = template.preset.clone();
        target.command.clear();
    }
    if !template.command.trim().is_empty() {
        target.command = template.command.clone();
        target.preset.clear();
    }
    if !template.task_environment_policy.trim().is_empty() {
        target.task_environment_policy = template.task_environment_policy.clone();
    }
}

pub fn apply_template(task: &mut TaskFile, template: &TaskFile) {
    if !template.description.is_empty() {
        task.description = template.description.clone();
    }
    if !template.planned_work.is_empty() {
        task.planned_work = template.planned_work.clone();
    }
    if template.work.has_stored_launch_data() {
        merge_task_launch_config(&mut task.work, &template.work);
    }
    if template.review.has_stored_launch_data() {
        merge_task_launch_config(&mut task.review, &template.review);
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
