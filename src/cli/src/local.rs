use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::execution_auth::{
    acquire_execution_authorization, clear_execution_authorization,
    inspect_execution_authorization,
};
use crate::model::{
    ArchivedTryState, DoCommandResult, DoneCommandResult, LocalExecutionHeader, LocalMode,
    LocalRuntimeState, LocalStatusResult, RedoableUndoneDoState, TaskStatus,
    TryArchiveResult, TryCommandResult, UndoCommandResult,
};
use crate::task::{
    append_archived_try, append_do_checkpoint, clear_redoable_undone_do,
    load_archived_try_for_task, load_redoable_undone_do, next_do_id, next_try_id,
    store_redoable_undone_do, ArchivedTryAppendInput,
};
use crate::task_store::{load_task, write_task_file};
use crate::workspace_lifecycle::sync_task_jj_binding;
use crate::vcs::{
    current_jj_change_id_in, current_jj_commit_id_in, jj_duplicate_change, jj_edit_change,
    jj_new_change, jj_restore_from_revision,
};
use crate::wire::LocalRuntimeStateDto;
use crate::workspace::{read_workspace_state, workspace_root_for, workspace_state_path};

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

#[derive(Debug, Clone)]
struct PendingArchivedTry {
    id: String,
    parent_node_id: String,
    task_id: String,
    workspace: String,
    description: String,
    origin_commit_id: String,
    change_id: String,
    commit_id: String,
}

fn local_runtime_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("runtime").join("local")
}

fn format_do_node_id(id: &str) -> String {
    format!("do:{id}")
}

fn format_try_node_id(id: &str) -> String {
    format!("try:{id}")
}

fn next_try_id_for_runtime(
    repo_root: &Path,
    task_id: &str,
    state: Option<&LocalRuntimeState>,
) -> Result<String> {
    let base = next_try_id(repo_root, task_id)?
        .parse::<usize>()
        .unwrap_or(1);
    let live = state
        .filter(|state| state.mode == LocalMode::Try)
        .and_then(|state| state.node_id.parse::<usize>().ok())
        .unwrap_or(0);
    Ok(std::cmp::max(base, live + 1).to_string())
}

pub fn local_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    local_runtime_dir(repo_root).join(format!("{workspace_name}.toml"))
}

fn ensure_local_runtime_dir(repo_root: &Path) -> Result<()> {
    let path = local_runtime_dir(repo_root);
    fs::create_dir_all(&path).map_err(|source| KimuraError::Io {
        context: format!("creating {}", path.display()),
        source,
    })
}

pub fn load_local_state(path: &Path) -> Result<Option<LocalRuntimeState>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let state =
        toml::from_str::<LocalRuntimeStateDto>(&raw).map_err(|source| KimuraError::TomlParse {
            path: path.to_path_buf(),
            source,
        })?;
    Ok(Some(state.into()))
}

pub fn write_local_state(path: &Path, state: &LocalRuntimeState) -> Result<()> {
    let dto = LocalRuntimeStateDto::from(state);
    let rendered = toml::to_string(&dto).map_err(|source| KimuraError::TomlSerialize {
        context: format!("local state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

pub fn clear_local_state(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn inspect_local_state(repo_root: &Path, workspace_name: &str) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name);
    let workspace_state = read_workspace_state(&workspace_state_path(repo_root, workspace_name));
    Ok(LocalStatusResult {
        workspace: workspace_name.to_string(),
        state_path: state_path.clone(),
        active_task_id: if workspace_state.paused {
            String::new()
        } else {
            workspace_state.task_id
        },
        state: load_local_state(&state_path)?,
    })
}

fn active_task_for_workspace(repo_root: &Path, workspace_name: &str) -> Result<String> {
    let workspace_state = read_workspace_state(&workspace_state_path(repo_root, workspace_name));
    if workspace_state.paused || workspace_state.task_id.is_empty() {
        return Err(TaskStateError::WorkspaceHasNoActiveTask {
            workspace: workspace_name.to_string(),
        }
        .into());
    }
    Ok(workspace_state.task_id)
}

fn ensure_task_open_for_local_execution(repo_root: &Path, task_id: &str) -> Result<()> {
    let task = load_task(repo_root, task_id)?;
    if task.status == TaskStatus::Accepted {
        return Err(TaskStateError::TaskAcceptedForExecution { task_id: task.id }.into());
    }
    Ok(())
}

fn ensure_execution_authorization(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    active_task_id: &str,
    description: &str,
    mode: LocalMode,
) -> Result<()> {
    let existing = inspect_execution_authorization(repo_root, workspace_name)?;
    match existing.authorization {
        Some(authorization)
            if authorization.task_id == active_task_id
                && existing.signature_valid
                && existing.writes_authorized =>
        {
            Ok(())
        }
        Some(authorization) if authorization.task_id == active_task_id => {
            Err(TaskStateError::InvalidLeaseSignature {
                workspace: workspace_name.to_string(),
            }
            .into())
        }
        Some(_) => Err(TaskStateError::ExecutionAuthorizationAlreadyActive {
            workspace: workspace_name.to_string(),
        }
        .into()),
        None => {
            acquire_execution_authorization(
                repo_root,
                workspace_name,
                workspace_root,
                active_task_id,
                description,
                mode,
            )?;
            Ok(())
        }
    }
}

fn build_local_execution_header(
    repo_root: &Path,
    task_id: &str,
    mode: LocalMode,
    local_intent: &str,
) -> Result<LocalExecutionHeader> {
    let task = load_task(repo_root, task_id)?;
    Ok(LocalExecutionHeader {
        task_id: task.id,
        task_title: task.title,
        workspace: task.jj.workspace,
        task_change_id: task.jj.change_id,
        mode,
        local_intent: local_intent.trim().to_string(),
    })
}

pub fn start_do_state(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    node_id: &str,
    description: &str,
    origin_commit_id: &str,
) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name);
    let state = LocalRuntimeState {
        workspace: workspace_name.to_string(),
        task_id: task_id.to_string(),
        mode: LocalMode::Do,
        node_id: node_id.to_string(),
        parent_node_id: String::new(),
        description: description.trim().to_string(),
        started_at: now_rfc3339(),
        origin_commit_id: origin_commit_id.to_string(),
    };
    write_local_state(&state_path, &state)?;
    sync_task_jj_binding(repo_root, workspace_name, task_id)?;
    inspect_local_state(repo_root, workspace_name)
}

pub fn start_try_state(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    node_id: &str,
    parent_node_id: &str,
    description: &str,
    origin_commit_id: &str,
) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name);
    let state = LocalRuntimeState {
        workspace: workspace_name.to_string(),
        task_id: task_id.to_string(),
        mode: LocalMode::Try,
        node_id: node_id.to_string(),
        parent_node_id: parent_node_id.to_string(),
        description: description.trim().to_string(),
        started_at: now_rfc3339(),
        origin_commit_id: origin_commit_id.to_string(),
    };
    write_local_state(&state_path, &state)?;
    sync_task_jj_binding(repo_root, workspace_name, task_id)?;
    inspect_local_state(repo_root, workspace_name)
}

pub fn clear_local_runtime(repo_root: &Path, workspace_name: &str) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    clear_local_state(&local_state_path(repo_root, workspace_name))?;
    inspect_local_state(repo_root, workspace_name)
}

fn capture_active_try(repo_root: &Path, state: &LocalRuntimeState) -> Result<PendingArchivedTry> {
    if state.mode != LocalMode::Try {
        return Err(TaskStateError::NoActiveTry {
            workspace: state.workspace.clone(),
        }
        .into());
    }

    let workspace_root = workspace_root_for(repo_root, &state.workspace)?;
    let change_id = current_jj_change_id_in(&workspace_root)?;
    let commit_id = current_jj_commit_id_in(&workspace_root)?;
    Ok(PendingArchivedTry {
        id: state.node_id.clone(),
        parent_node_id: state.parent_node_id.clone(),
        task_id: state.task_id.clone(),
        workspace: state.workspace.clone(),
        description: state.description.clone(),
        origin_commit_id: state.origin_commit_id.clone(),
        change_id,
        commit_id,
    })
}

fn persist_archived_try(
    repo_root: &Path,
    archived: &PendingArchivedTry,
) -> Result<TryArchiveResult> {
    append_archived_try(
        repo_root,
        &ArchivedTryAppendInput {
            task_id: archived.task_id.clone(),
            try_id: archived.id.clone(),
            parent_node_id: archived.parent_node_id.clone(),
            workspace: archived.workspace.clone(),
            description: archived.description.clone(),
            origin_commit_id: archived.origin_commit_id.clone(),
            change_id: archived.change_id.clone(),
            commit_id: archived.commit_id.clone(),
        },
    )
}

pub fn load_archived_try(
    repo_root: &Path,
    task_id: &str,
    try_id: &str,
) -> Result<ArchivedTryState> {
    load_archived_try_for_task(repo_root, task_id, try_id)
}

pub fn promote_archived_try(
    repo_root: &Path,
    workspace_name: &str,
    archived: &ArchivedTryState,
) -> Result<()> {
    if archived.commit_id.trim().is_empty() {
        return Err(KimuraError::ConfigShape(format!(
            "archived try {} is missing native jj commit metadata",
            archived.id
        )));
    }
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let duplicated_change_id = jj_duplicate_change(&workspace_root, &archived.commit_id)?;
    jj_edit_change(&workspace_root, &duplicated_change_id)?;
    jj_restore_from_revision(&workspace_root, &duplicated_change_id)
}

pub fn execute_do(
    repo_root: &Path,
    workspace_name: &str,
    use_current_try: bool,
    archived_try_id: Option<&str>,
    description: Option<&str>,
) -> Result<DoCommandResult> {
    let active_task_id = active_task_for_workspace(repo_root, workspace_name)?;
    ensure_task_open_for_local_execution(repo_root, &active_task_id)?;
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let local = inspect_local_state(repo_root, workspace_name)?;

    match local.state {
        None => {
            if use_current_try {
                return Err(TaskStateError::NoActiveTry {
                    workspace: workspace_name.to_string(),
                }
                .into());
            }
            if let Some(archived_try_id) = archived_try_id {
                let latest_task = load_task(repo_root, &active_task_id)?;
                let archived = load_archived_try(repo_root, &active_task_id, archived_try_id)?;
                if archived.task_id != active_task_id {
                    return Err(TaskStateError::ArchivedTryWrongTask {
                        try_id: archived.id,
                        task_id: archived.task_id,
                        active_task_id,
                    }
                    .into());
                }
                ensure_execution_authorization(
                    repo_root,
                    workspace_name,
                    &workspace_root,
                    &active_task_id,
                    &archived.description,
                    LocalMode::Do,
                )?;
                promote_archived_try(repo_root, workspace_name, &archived)?;
                write_task_file(&latest_task)?;
                let do_id = next_do_id(repo_root, &active_task_id)?;
                let local_status = start_do_state(
                    repo_root,
                    workspace_name,
                    &active_task_id,
                    &do_id,
                    &archived.description,
                    &archived.origin_commit_id,
                )?;
                clear_redoable_undone_do(repo_root, &active_task_id)?;
                let execution_header = build_local_execution_header(
                    repo_root,
                    &active_task_id,
                    LocalMode::Do,
                    &archived.description,
                )?;
                return Ok(DoCommandResult {
                    message: "Promoted archived try into active do".to_string(),
                    archived_try: None,
                    execution_header,
                    local_status,
                });
            }

            let description = description.unwrap_or_default();
            ensure_execution_authorization(
                repo_root,
                workspace_name,
                &workspace_root,
                &active_task_id,
                description,
                LocalMode::Do,
            )?;
            let do_id = next_do_id(repo_root, &active_task_id)?;
            let origin_commit_id = current_jj_commit_id_in(&workspace_root)?;
            let local_status = start_do_state(
                repo_root,
                workspace_name,
                &active_task_id,
                &do_id,
                description,
                &origin_commit_id,
            )?;
            clear_redoable_undone_do(repo_root, &active_task_id)?;
            let execution_header = build_local_execution_header(
                repo_root,
                &active_task_id,
                LocalMode::Do,
                description,
            )?;
            Ok(DoCommandResult {
                message: "Started active do".to_string(),
                archived_try: None,
                execution_header,
                local_status,
            })
        }
        Some(state) if state.mode == LocalMode::Do => Err(TaskStateError::ActiveLocalDo {
            workspace: workspace_name.to_string(),
        }
        .into()),
        Some(state) => {
            if use_current_try {
                let do_id = next_do_id(repo_root, &active_task_id)?;
                let local_status = start_do_state(
                    repo_root,
                    workspace_name,
                    &active_task_id,
                    &do_id,
                    &state.description,
                    &state.origin_commit_id,
                )?;
                clear_redoable_undone_do(repo_root, &active_task_id)?;
                let execution_header = build_local_execution_header(
                    repo_root,
                    &active_task_id,
                    LocalMode::Do,
                    &state.description,
                )?;
                return Ok(DoCommandResult {
                    message: "Promoted current try into active do".to_string(),
                    archived_try: None,
                    execution_header,
                    local_status,
                });
            }

            let archived_current = capture_active_try(repo_root, &state)?;
            if let Some(archived_try_id) = archived_try_id {
                let latest_task = load_task(repo_root, &active_task_id)?;
                let archived = load_archived_try(repo_root, &active_task_id, archived_try_id)?;
                if archived.task_id != active_task_id {
                    return Err(TaskStateError::ArchivedTryWrongTask {
                        try_id: archived.id,
                        task_id: archived.task_id,
                        active_task_id,
                    }
                    .into());
                }
                promote_archived_try(repo_root, workspace_name, &archived)?;
                write_task_file(&latest_task)?;
                let do_id = next_do_id(repo_root, &active_task_id)?;
                let local_status = start_do_state(
                    repo_root,
                    workspace_name,
                    &active_task_id,
                    &do_id,
                    &archived.description,
                    &archived.origin_commit_id,
                )?;
                clear_redoable_undone_do(repo_root, &active_task_id)?;
                let archived_current = persist_archived_try(repo_root, &archived_current)?;
                let execution_header = build_local_execution_header(
                    repo_root,
                    &active_task_id,
                    LocalMode::Do,
                    &archived.description,
                )?;
                return Ok(DoCommandResult {
                    message: "Promoted archived try into active do".to_string(),
                    archived_try: Some(archived_current),
                    execution_header,
                    local_status,
                });
            }

            let description = description.unwrap_or_default();
            let latest_task = load_task(repo_root, &active_task_id)?;
            jj_new_change(&workspace_root, &state.origin_commit_id, Some(description))?;
            write_task_file(&latest_task)?;
            let do_id = next_do_id(repo_root, &active_task_id)?;
            let local_status = start_do_state(
                repo_root,
                workspace_name,
                &active_task_id,
                &do_id,
                description,
                &state.origin_commit_id,
            )?;
            clear_redoable_undone_do(repo_root, &active_task_id)?;
            let archived_current = persist_archived_try(repo_root, &archived_current)?;
            let execution_header = build_local_execution_header(
                repo_root,
                &active_task_id,
                LocalMode::Do,
                description,
            )?;
            Ok(DoCommandResult {
                message: "Started active do from try origin".to_string(),
                archived_try: Some(archived_current),
                execution_header,
                local_status,
            })
        }
    }
}

pub fn execute_redo(repo_root: &Path, workspace_name: &str) -> Result<DoCommandResult> {
    let active_task_id = active_task_for_workspace(repo_root, workspace_name)?;
    ensure_task_open_for_local_execution(repo_root, &active_task_id)?;
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let local = inspect_local_state(repo_root, workspace_name)?;
    if local.state.is_some() {
        return Err(TaskStateError::RedoWhileLocalExecutionActive {
            workspace: workspace_name.to_string(),
        }
        .into());
    }

    let redoable = load_redoable_undone_do(repo_root, &active_task_id)?;
    if redoable.id.trim().is_empty() {
        return Err(TaskStateError::NoRedoableUndoneDo {
            task_id: active_task_id,
        }
        .into());
    }
    ensure_execution_authorization(
        repo_root,
        workspace_name,
        &workspace_root,
        &active_task_id,
        &redoable.description,
        LocalMode::Do,
    )?;
    jj_edit_change(&workspace_root, &redoable.change_id)?;
    jj_restore_from_revision(&workspace_root, &redoable.commit_id)?;
    clear_redoable_undone_do(repo_root, &active_task_id)?;
    let local_status = start_do_state(
        repo_root,
        workspace_name,
        &active_task_id,
        &redoable.id,
        &redoable.description,
        &redoable.origin_commit_id,
    )?;
    let execution_header = build_local_execution_header(
        repo_root,
        &active_task_id,
        LocalMode::Do,
        &redoable.description,
    )?;
    Ok(DoCommandResult {
        message: "Redid undone do".to_string(),
        archived_try: None,
        execution_header,
        local_status,
    })
}

pub fn execute_try(
    repo_root: &Path,
    workspace_name: &str,
    description: &str,
) -> Result<TryCommandResult> {
    let active_task_id = active_task_for_workspace(repo_root, workspace_name)?;
    ensure_task_open_for_local_execution(repo_root, &active_task_id)?;
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let local = inspect_local_state(repo_root, workspace_name)?;

    match local.state {
        None => {
            ensure_execution_authorization(
                repo_root,
                workspace_name,
                &workspace_root,
                &active_task_id,
                description,
                LocalMode::Try,
            )?;
            let try_id = next_try_id_for_runtime(repo_root, &active_task_id, None)?;
            let origin_commit_id = current_jj_commit_id_in(&workspace_root)?;
            jj_new_change(&workspace_root, &origin_commit_id, Some(description))?;
            clear_redoable_undone_do(repo_root, &active_task_id)?;
            let local_status = start_try_state(
                repo_root,
                workspace_name,
                &active_task_id,
                &try_id,
                "task",
                description,
                &origin_commit_id,
            )?;
            let execution_header = build_local_execution_header(
                repo_root,
                &active_task_id,
                LocalMode::Try,
                description,
            )?;
            Ok(TryCommandResult {
                message: "Started try set".to_string(),
                archived_try: None,
                execution_header,
                local_status,
            })
        }
        Some(state) if state.mode == LocalMode::Do => {
            let latest_task = load_task(repo_root, &active_task_id)?;
            clear_redoable_undone_do(repo_root, &active_task_id)?;
            let try_id = next_try_id_for_runtime(repo_root, &active_task_id, Some(&state))?;
            let origin_commit_id = current_jj_commit_id_in(&workspace_root)?;
            jj_new_change(&workspace_root, &origin_commit_id, Some(description))?;
            write_task_file(&latest_task)?;
            let local_status = start_try_state(
                repo_root,
                workspace_name,
                &active_task_id,
                &try_id,
                &format_do_node_id(&state.node_id),
                description,
                &origin_commit_id,
            )?;
            let execution_header = build_local_execution_header(
                repo_root,
                &active_task_id,
                LocalMode::Try,
                description,
            )?;
            Ok(TryCommandResult {
                message: "Switched from active do into try mode".to_string(),
                archived_try: None,
                execution_header,
                local_status,
            })
        }
        Some(state) => {
            let archived_try = capture_active_try(repo_root, &state)?;
            let latest_task = load_task(repo_root, &active_task_id)?;
            clear_redoable_undone_do(repo_root, &active_task_id)?;
            let try_id = next_try_id_for_runtime(repo_root, &active_task_id, Some(&state))?;
            let parent_commit_id = current_jj_commit_id_in(&workspace_root)?;
            jj_new_change(&workspace_root, &parent_commit_id, Some(description))?;
            write_task_file(&latest_task)?;
            let local_status = start_try_state(
                repo_root,
                workspace_name,
                &active_task_id,
                &try_id,
                &format_try_node_id(&state.node_id),
                description,
                &parent_commit_id,
            )?;
            let archived_try = persist_archived_try(repo_root, &archived_try)?;
            let execution_header = build_local_execution_header(
                repo_root,
                &active_task_id,
                LocalMode::Try,
                description,
            )?;
            Ok(TryCommandResult {
                message: "Started next try from current try".to_string(),
                archived_try: Some(archived_try),
                execution_header,
                local_status,
            })
        }
    }
}

pub fn execute_undo(repo_root: &Path, workspace_name: &str) -> Result<UndoCommandResult> {
    let local = inspect_local_state(repo_root, workspace_name)?;
    let Some(state) = local.state else {
        return Err(TaskStateError::NoActiveLocalState {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    if state.mode == LocalMode::Try {
        return Err(TaskStateError::UndoWhileTryActive {
            workspace: workspace_name.to_string(),
        }
        .into());
    }

    let authorization = inspect_execution_authorization(repo_root, workspace_name)?;
    let Some(_authorization) = authorization.authorization else {
        return Err(TaskStateError::NoActiveExecutionAuthorization {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    if !authorization.signature_valid || !authorization.writes_authorized {
        return Err(TaskStateError::InvalidLeaseSignature {
            workspace: workspace_name.to_string(),
        }
        .into());
    }

    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let undone_do = RedoableUndoneDoState {
        id: state.node_id.clone(),
        description: state.description.clone(),
        workspace: workspace_name.to_string(),
        origin_commit_id: state.origin_commit_id.clone(),
        change_id: current_jj_change_id_in(&workspace_root)?,
        commit_id: current_jj_commit_id_in(&workspace_root)?,
        cleared_at: now_rfc3339(),
    };
    store_redoable_undone_do(repo_root, &state.task_id, undone_do.clone())?;
    if !state.origin_commit_id.trim().is_empty() {
        jj_restore_from_revision(&workspace_root, &state.origin_commit_id)?;
    }
    sync_task_jj_binding(repo_root, workspace_name, &state.task_id)?;
    let local_status = clear_local_runtime(repo_root, workspace_name)?;
    let execution_authorization_status =
        clear_execution_authorization(repo_root, workspace_name)?;
    Ok(UndoCommandResult {
        undone_do,
        local_status,
        execution_authorization_status,
    })
}

pub fn execute_done(repo_root: &Path, workspace_name: &str) -> Result<DoneCommandResult> {
    let local = inspect_local_state(repo_root, workspace_name)?;
    let Some(state) = local.state else {
        return Err(TaskStateError::NoActiveLocalState {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    if state.mode == LocalMode::Try {
        return Err(TaskStateError::DoneWhileTryActive {
            workspace: workspace_name.to_string(),
        }
        .into());
    }

    let authorization = inspect_execution_authorization(repo_root, workspace_name)?;
    let Some(_authorization) = authorization.authorization else {
        return Err(TaskStateError::NoActiveExecutionAuthorization {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    if !authorization.signature_valid || !authorization.writes_authorized {
        return Err(TaskStateError::InvalidLeaseSignature {
            workspace: workspace_name.to_string(),
        }
        .into());
    }

    let checkpoint = append_do_checkpoint(
        repo_root,
        &state.node_id,
        workspace_name,
        &state.task_id,
        &state.description,
    )?;
    let local_status = clear_local_runtime(repo_root, workspace_name)?;
    let execution_authorization_status =
        clear_execution_authorization(repo_root, workspace_name)?;
    Ok(DoneCommandResult {
        checkpoint,
        local_status,
        execution_authorization_status,
    })
}
