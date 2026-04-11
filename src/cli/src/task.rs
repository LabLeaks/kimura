use std::fs;
use std::path::{Path, PathBuf};
use std::collections::{BTreeSet, HashMap};

use chrono::Utc;
use sha2::{Digest, Sha256};

use crate::acceptance::{accept_task as evaluate_task_accept, check_task as evaluate_task_checks};
use crate::audit::{build_review_packet, create_signoff_artifact};
use crate::error::{Result, TaskStateError, TjjError};
use crate::lease::clear_lease_state;
use crate::local::{clear_local_state, local_state_path};
use crate::model::{
    AcceptResult, ArchivedTryState, CancelResult, CheckResult, CloseoutState, DoCheckpoint,
    JjBinding, ReviewPacket, ReviewVerdict, SignoffResult, TaskContext, TaskFile, TaskStatus,
    TryArchiveResult, TjjConfig,
};
use crate::template::{default_template_path, resolve_template_ref};
use crate::vcs::{current_jj_change_id_in, jj_workspace_add};
use crate::wire::{TaskFileDto, TaskIdStateDto};
use crate::workspace::{
    current_workspace_root, list_workspaces, read_workspace_task_id, workspace_root_for,
    workspace_state_path, write_workspace_task_id,
};

#[derive(Debug, Clone)]
pub struct CreateTaskRequest {
    pub title: String,
    pub parent_task: String,
    pub template_ref: Option<String>,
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
    .map_err(|source| TjjError::JsonSerialize {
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

fn merge_unique_strings(target: &mut Vec<String>, source: &[String]) {
    for item in source {
        if !target.iter().any(|existing| existing == item) {
            target.push(item.clone());
        }
    }
}

pub fn next_task_id(repo_root: &Path, tasks_dir: &Path) -> Result<String> {
    ensure_task_id_runtime_dir(repo_root)?;
    let state_path = task_id_state_path(repo_root);
    let mut state = if state_path.exists() {
        let raw = fs::read_to_string(&state_path).map_err(|source| TjjError::Io {
            context: format!("reading {}", state_path.display()),
            source,
        })?;
        toml::from_str::<TaskIdStateDto>(&raw).map_err(|source| TjjError::TomlParse {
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
        contract_digest: String::new(),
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
        archived_tries: Vec::new(),
        acceptance: Vec::new(),
        closeout: CloseoutState::default(),
    }
}

fn inherit_parent_context(task: &mut TaskFile, parent: &TaskFile) {
    merge_unique_strings(&mut task.context.refs, &parent.context.refs);
    merge_unique_strings(&mut task.context.guidance, &parent.context.guidance);
}

fn resolve_task_path(repo_root: &Path, task_id: &str) -> Result<PathBuf> {
    let config = crate::config::load_repo_config(repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    find_task_path_by_id(&tasks_dir, task_id)
}

fn clear_task_runtime_bindings_except(
    repo_root: &Path,
    task_id: &str,
    keep_workspace: Option<&str>,
) -> Result<Vec<String>> {
    let workspaces_dir = repo_root.join(".tjj").join("workspaces");
    let mut cleared = Vec::new();
    let Ok(entries) = fs::read_dir(&workspaces_dir) else {
        return Ok(cleared);
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        let Some(workspace_name) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        if keep_workspace.is_some_and(|value| value == workspace_name) {
            continue;
        }
        if read_workspace_task_id(&path) != task_id {
            continue;
        }

        write_workspace_task_id(&path, "")?;
        clear_lease_state(&crate::lease::lease_state_path(repo_root, workspace_name))?;
        clear_local_state(&local_state_path(repo_root, workspace_name))?;
        cleared.push(workspace_name.to_string());
    }

    cleared.sort();
    Ok(cleared)
}

fn clear_task_runtime_bindings(repo_root: &Path, task_id: &str) -> Result<Vec<String>> {
    clear_task_runtime_bindings_except(repo_root, task_id, None)
}

fn default_task_workspace_name(task_id: &str) -> String {
    format!("task-{task_id}")
}

fn managed_workspace_root_dir(repo_root: &Path) -> PathBuf {
    let repo_name = repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repo");
    repo_root
        .parent()
        .unwrap_or(repo_root)
        .join(format!(".{repo_name}-tjj-workspaces"))
}

fn managed_workspace_path(repo_root: &Path, task_id: &str) -> PathBuf {
    managed_workspace_root_dir(repo_root).join(default_task_workspace_name(task_id))
}

fn ensure_task_workspace_home(
    repo_root: &Path,
    task: &TaskFile,
    current_workspace_name: &str,
) -> Result<(String, PathBuf)> {
    let workspaces = list_workspaces();
    if !task.jj.workspace.trim().is_empty() {
        if let Some(existing) = workspaces
            .iter()
            .find(|workspace| workspace.name == task.jj.workspace)
        {
            return Ok((existing.name.clone(), existing.root.clone()));
        }
    }

    let current_workspace_root = current_workspace_root();
    if current_workspace_root.as_deref() == Some(repo_root) {
        return Ok((current_workspace_name.to_string(), repo_root.to_path_buf()));
    }

    let workspace_name = if task.jj.workspace.trim().is_empty() {
        default_task_workspace_name(&task.id)
    } else {
        task.jj.workspace.clone()
    };
    let workspace_path = managed_workspace_path(repo_root, &task.id);
    if !workspaces.iter().any(|workspace| workspace.name == workspace_name) {
        jj_workspace_add(repo_root, &workspace_path, &workspace_name)?;
    }
    Ok((workspace_name, workspace_path))
}

fn ensure_managed_task_workspace_home(repo_root: &Path, task: &TaskFile) -> Result<(String, PathBuf)> {
    let workspaces = list_workspaces();
    if !task.jj.workspace.trim().is_empty() {
        if let Some(existing) = workspaces
            .iter()
            .find(|workspace| workspace.name == task.jj.workspace)
        {
            return Ok((existing.name.clone(), existing.root.clone()));
        }
    }

    let workspace_name = if task.jj.workspace.trim().is_empty() {
        default_task_workspace_name(&task.id)
    } else {
        task.jj.workspace.clone()
    };
    let workspace_path = managed_workspace_path(repo_root, &task.id);
    if !workspaces.iter().any(|workspace| workspace.name == workspace_name) {
        jj_workspace_add(repo_root, &workspace_path, &workspace_name)?;
    }
    Ok((workspace_name, workspace_path))
}

pub fn create_task(
    repo_root: &Path,
    config: &TjjConfig,
    request: &CreateTaskRequest,
) -> Result<TaskFile> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    fs::create_dir_all(&tasks_dir).map_err(|source| TjjError::Io {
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

pub fn start_task(
    repo_root: &Path,
    config: &TjjConfig,
    workspace_name: &str,
    task_id: &str,
) -> Result<TaskFile> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let task_path = find_task_path_by_id(&tasks_dir, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let (target_workspace_name, target_workspace_root) =
        ensure_task_workspace_home(repo_root, &task, workspace_name)?;
    clear_task_runtime_bindings_except(repo_root, &task.id, Some(&target_workspace_name))?;
    task.jj.workspace = target_workspace_name.clone();
    task.jj.change_id = current_jj_change_id_in(&target_workspace_root)?;
    write_task_file(&task)?;
    write_workspace_task_id(
        &workspace_state_path(repo_root, &target_workspace_name),
        task_id,
    )?;
    Ok(task)
}

pub fn ensure_task_home_binding(
    repo_root: &Path,
    task_id: &str,
) -> Result<TaskFile> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let (target_workspace_name, target_workspace_root) =
        ensure_managed_task_workspace_home(repo_root, &task)?;
    clear_task_runtime_bindings_except(repo_root, &task.id, Some(&target_workspace_name))?;
    task.jj.workspace = target_workspace_name.clone();
    task.jj.change_id = current_jj_change_id_in(&target_workspace_root)?;
    write_task_file(&task)?;
    write_workspace_task_id(
        &workspace_state_path(repo_root, &target_workspace_name),
        task_id,
    )?;
    Ok(task)
}

pub fn sync_task_jj_binding(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
) -> Result<TaskFile> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    task.jj.workspace = workspace_name.to_string();
    task.jj.change_id = current_jj_change_id_in(&workspace_root)?;
    write_task_file(&task)?;
    Ok(task)
}

pub fn append_do_checkpoint(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    description: &str,
) -> Result<DoCheckpoint> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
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

pub fn active_task(repo_root: &Path, workspace_name: &str) -> Result<Option<TaskFile>> {
    let active_task_id = read_workspace_task_id(&workspace_state_path(repo_root, workspace_name));
    if active_task_id.is_empty() {
        return Ok(None);
    }

    let task_path = resolve_task_path(repo_root, &active_task_id).map_err(|error| match error {
        TjjError::TaskState(TaskStateError::NotFound { .. }) => {
            TaskStateError::WorkspaceTaskFileMissing {
                task_id: active_task_id.clone(),
            }
            .into()
        }
        other => other,
    })?;
    parse_task_file(&task_path).map(Some)
}

pub fn load_task(repo_root: &Path, task_id: &str) -> Result<TaskFile> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    parse_task_file(&task_path)
}

fn load_live_tasks(tasks_dir: &Path) -> Result<Vec<TaskFile>> {
    let mut tasks = Vec::new();
    for entry in fs::read_dir(tasks_dir).map_err(|source| TjjError::Io {
        context: format!("reading {}", tasks_dir.display()),
        source,
    })? {
        let entry = entry.map_err(|source| TjjError::Io {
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
    for entry in fs::read_dir(&archive_dir).map_err(|source| TjjError::Io {
        context: format!("reading {}", archive_dir.display()),
        source,
    })? {
        let entry = entry.map_err(|source| TjjError::Io {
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

pub fn load_descendant_tasks(repo_root: &Path, task_id: &str) -> Result<Vec<TaskFile>> {
    let config = crate::config::load_repo_config(repo_root)?;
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

pub fn load_rolled_up_descendant_tasks(repo_root: &Path, task_id: &str) -> Result<Vec<TaskFile>> {
    let config = crate::config::load_repo_config(repo_root)?;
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
    force_archive: bool,
) -> Result<CancelResult> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let cleared_workspaces = clear_task_runtime_bindings(repo_root, &task.id)?;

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

pub fn accept_existing_task(
    repo_root: &Path,
    config: &TjjConfig,
    task_id: &str,
    note: String,
) -> Result<AcceptResult> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let live_descendants = live_descendant_task_ids(&tasks_dir, task_id)?;
    if !live_descendants.is_empty() {
        return Err(TaskStateError::LiveDescendants {
            task_id: task_id.to_string(),
            descendant_ids: live_descendants.join(", "),
        }
        .into());
    }

    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let result = evaluate_task_accept(repo_root, config, &mut task, note)?;
    write_task_file(&task)?;
    Ok(result)
}

pub fn check_existing_task(
    repo_root: &Path,
    task_id: &str,
) -> Result<CheckResult> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let result = evaluate_task_checks(&mut task)?;
    write_task_file(&task)?;
    Ok(result)
}

pub fn cancel_task(
    repo_root: &Path,
    config: &TjjConfig,
    task_id: &str,
    no_archive: bool,
) -> Result<CancelResult> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let cascaded_task_ids = descendant_task_ids_postorder(&tasks_dir, task_id)?;
    let mut descendant_archived = false;
    for descendant_id in &cascaded_task_ids {
        let descendant_result =
            cancel_single_task(repo_root, &tasks_dir, descendant_id, no_archive, false)?;
        descendant_archived |= descendant_result.archived;
    }

    let mut result = cancel_single_task(
        repo_root,
        &tasks_dir,
        task_id,
        no_archive,
        descendant_archived,
    )?;
    result.cascaded_task_ids = cascaded_task_ids;
    Ok(result)
}

pub fn review_task(
    repo_root: &Path,
    task_id: &str,
    review_id: &str,
) -> Result<ReviewPacket> {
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

    build_review_packet(
        repo_root,
        &task,
        review,
    )
}

pub fn signoff_task(
    repo_root: &Path,
    config: &TjjConfig,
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

pub fn task_has_execution_history(task: &TaskFile) -> bool {
    !task.jj.change_id.is_empty()
        || !task.jj.workspace.is_empty()
        || !task.do_history.is_empty()
        || !task.archived_tries.is_empty()
        || !task.closeout.accepted_at.is_empty()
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
    task.status = TaskStatus::Canceled;
    task.closeout.canceled_at = Utc::now().to_rfc3339();
    task.closeout.archived_at = task.closeout.canceled_at.clone();

    let archive_path = archive_dir.join(format!("{}.toml", task.id));
    task.path = archive_path.clone();
    write_task_file(task)?;
    delete_task_file(&original_path)?;
    Ok(archive_path)
}

pub fn archive_task_for_rollup(
    repo_root: &Path,
    tasks_dir: &Path,
    task_id: &str,
    rollup_id: &str,
) -> Result<PathBuf> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    clear_task_runtime_bindings(repo_root, &task.id)?;

    let archive_dir = archived_tasks_dir(tasks_dir);
    fs::create_dir_all(&archive_dir).map_err(|source| TjjError::Io {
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
    let dto = toml::from_str::<TaskFileDto>(&raw).map_err(|source| TjjError::TomlParse {
        path: path.to_path_buf(),
        source,
    })?;
    let task = dto.into_domain(path.to_path_buf());
    validate_task_contract_digest(&task)?;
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
    let mut task = task.clone();
    stamp_or_validate_task_contract_digest(&mut task)?;
    let dto = TaskFileDto::from(&task);
    let rendered = toml::to_string(&dto).map_err(|source| TjjError::TomlSerialize {
        context: format!("task file {}", task.path.display()),
        source,
    })?;
    fs::write(&task.path, rendered).map_err(|source| TjjError::Io {
        context: format!("writing {}", task.path.display()),
        source,
    })
}
