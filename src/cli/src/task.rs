use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::acceptance::{accept_task as evaluate_task_accept, check_task as evaluate_task_checks};
use crate::audit::{build_review_packet, create_signoff_artifact};
use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::{
    AcceptResult, AcceptanceStatus, ArchivedTryState, CheckResult, CloseoutState, DoCheckpoint,
    JjBinding, KimuraConfig, ReviewPacket, ReviewVerdict, SignoffResult, TaskCloneResult, TaskFile,
    TaskStatus, TryArchiveResult,
};
use crate::task_graph::ensure_no_live_descendants;
use crate::task_store::{
    create_task_file, load_task, next_task_id, parse_task_file, resolve_task_path, write_task_file,
};
use crate::task_workspace::{default_task_workspace_name, managed_workspace_path};
use crate::template::{default_template_path, resolve_template_ref};
use crate::vcs::{
    current_jj_change_id_in, jj_duplicate_change, jj_edit_change, jj_restore_from_revision,
};
use crate::workspace::apply_workspace_permission_friction;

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

fn clone_task_contract(source: &TaskFile, path: PathBuf, task_id: String) -> TaskFile {
    let mut task = TaskFile {
        path,
        id: task_id,
        contract_digest: String::new(),
        cloned_from_task: source.id.clone(),
        has_clones: false,
        title: source.title.clone(),
        status: TaskStatus::Planned,
        parent_task: source.parent_task.clone(),
        depends_on: source.depends_on.clone(),
        description: source.description.clone(),
        planned_work: source.planned_work.clone(),
        context: source.context.clone(),
        jj: JjBinding::default(),
        do_history: Vec::new(),
        archived_tries: Vec::new(),
        closeout: CloseoutState::default(),
        acceptance: source.acceptance.clone(),
    };
    for item in &mut task.acceptance {
        item.status = AcceptanceStatus::Pending;
    }
    task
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

pub fn clone_task(
    repo_root: &Path,
    config: &KimuraConfig,
    source_task_id: &str,
) -> Result<TaskCloneResult> {
    let mut source = load_task(repo_root, source_task_id)?;
    if source.jj.workspace.trim().is_empty() || source.jj.change_id.trim().is_empty() {
        return Err(TaskStateError::TaskMissingWorkspaceForClone { task_id: source.id }.into());
    }

    let tasks_dir = repo_root.join(&config.tasks_directory);
    let cloned_task_id = next_task_id(repo_root, &tasks_dir)?;
    let workspace_name = default_task_workspace_name(&cloned_task_id);
    let workspace_root = managed_workspace_path(repo_root, &cloned_task_id);
    crate::vcs::jj_workspace_add(repo_root, &workspace_root, &workspace_name)?;
    let duplicated_change_id = jj_duplicate_change(&workspace_root, &source.jj.change_id)?;
    jj_edit_change(&workspace_root, &duplicated_change_id)?;
    jj_restore_from_revision(&workspace_root, &duplicated_change_id)?;

    let task_path = tasks_dir.join(format!("{cloned_task_id}.toml"));
    let mut cloned = clone_task_contract(&source, task_path, cloned_task_id);
    cloned.jj.workspace = workspace_name;
    cloned.jj.change_id = current_jj_change_id_in(&workspace_root)?;
    source.has_clones = true;
    write_task_file(&source)?;
    write_task_file(&cloned)?;
    apply_workspace_permission_friction(repo_root, &workspace_root)?;

    Ok(TaskCloneResult {
        source_task_id: source.id,
        task: cloned,
        workspace_root,
    })
}

pub fn append_do_checkpoint(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    description: &str,
) -> Result<DoCheckpoint> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let workspace_root = crate::workspace::workspace_root_for(repo_root, workspace_name)?;
    task.jj.workspace = workspace_name.to_string();
    task.jj.change_id = current_jj_change_id_in(&workspace_root)?;
    let checkpoint = DoCheckpoint {
        description: description.trim().to_string(),
        workspace: workspace_name.to_string(),
        change_id: task.jj.change_id.clone(),
        recorded_at: Utc::now().to_rfc3339(),
    };
    task.do_history.push(checkpoint.clone());
    write_task_file(&task)?;
    Ok(checkpoint)
}

fn next_archived_try_id(task: &TaskFile) -> String {
    let highest = task
        .archived_tries
        .iter()
        .filter_map(|item| item.id.parse::<usize>().ok())
        .max()
        .unwrap_or(0);
    (highest + 1).to_string()
}

pub fn append_archived_try(
    repo_root: &Path,
    task_id: &str,
    workspace_name: &str,
    description: &str,
    origin_commit_id: &str,
    change_id: &str,
    commit_id: &str,
) -> Result<TryArchiveResult> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let try_id = next_archived_try_id(&task);
    task.archived_tries.push(ArchivedTryState {
        id: try_id.clone(),
        task_id: task.id.clone(),
        workspace: workspace_name.to_string(),
        description: description.trim().to_string(),
        origin_commit_id: origin_commit_id.to_string(),
        created_at: Utc::now().to_rfc3339(),
        change_id: change_id.to_string(),
        commit_id: commit_id.to_string(),
        patch_file: String::new(),
    });
    write_task_file(&task)?;
    Ok(TryArchiveResult {
        try_id,
        change_id: change_id.to_string(),
        commit_id: commit_id.to_string(),
    })
}

pub fn load_archived_try_for_task(
    repo_root: &Path,
    task_id: &str,
    try_id: &str,
) -> Result<ArchivedTryState> {
    let task = load_task(repo_root, task_id)?;
    task.archived_tries
        .into_iter()
        .find(|item| item.id == try_id)
        .ok_or_else(|| {
            TaskStateError::ArchivedTryNotFound {
                try_id: try_id.to_string(),
            }
            .into()
        })
}

pub fn accept_existing_task(
    repo_root: &Path,
    config: &KimuraConfig,
    task_id: &str,
    note: String,
) -> Result<AcceptResult> {
    ensure_no_live_descendants(repo_root, config, task_id)?;

    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let result = evaluate_task_accept(repo_root, config, &mut task, note)?;
    write_task_file(&task)?;
    Ok(result)
}

pub fn check_existing_task(repo_root: &Path, task_id: &str) -> Result<CheckResult> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let result = evaluate_task_checks(&mut task)?;
    write_task_file(&task)?;
    Ok(result)
}

pub fn review_task(repo_root: &Path, task_id: &str, review_id: &str) -> Result<ReviewPacket> {
    let task = load_task(repo_root, task_id)?;
    let review = task
        .acceptance
        .iter()
        .find(|item| item.id == review_id)
        .ok_or_else(|| TaskStateError::ReviewNotFound {
            review_id: review_id.to_string(),
        })?;
    if !review.is_review() {
        return Err(TaskStateError::ItemNotReview {
            review_id: review_id.to_string(),
        }
        .into());
    }

    build_review_packet(repo_root, &task, review)
}

pub fn signoff_task(
    repo_root: &Path,
    config: &KimuraConfig,
    task_id: &str,
    review_id: &str,
    verdict: ReviewVerdict,
    summary: &str,
    reviewer_profile: Option<&str>,
) -> Result<SignoffResult> {
    let task = load_task(repo_root, task_id)?;
    let review = task
        .acceptance
        .iter()
        .find(|item| item.id == review_id)
        .ok_or_else(|| TaskStateError::ReviewNotFound {
            review_id: review_id.to_string(),
        })?;
    if !review.is_review() {
        return Err(TaskStateError::ItemNotReview {
            review_id: review_id.to_string(),
        }
        .into());
    }

    create_signoff_artifact(
        repo_root,
        config,
        &task,
        review,
        verdict,
        summary,
        reviewer_profile,
    )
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
