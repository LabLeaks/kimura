use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::lease::{acquire_task_lease, clear_execution_authorization, inspect_lease};
use crate::model::{
    ArchivedTryState, DoCommandResult, DoneCommandResult, LocalMode, LocalRetrievalPacket,
    LocalRuntimeState, LocalStatusResult, TaskStatus, TryArchiveResult, TryCommandResult,
};
use crate::task::{append_archived_try, append_do_checkpoint, load_archived_try_for_task};
use crate::task_store::{load_task, write_task_file};
use crate::task_workspace::sync_task_jj_binding;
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

fn ensure_task_lease(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    active_task_id: &str,
    description: &str,
    mode: LocalMode,
) -> Result<()> {
    let existing = inspect_lease(repo_root, workspace_name)?;
    match existing.lease {
        Some(lease)
            if lease.task_id == active_task_id
                && existing.signature_valid
                && existing.writes_authorized =>
        {
            Ok(())
        }
        Some(lease) if lease.task_id == active_task_id => {
            Err(TaskStateError::InvalidLeaseSignature {
                workspace: workspace_name.to_string(),
            }
            .into())
        }
        Some(_) => Err(TaskStateError::LeaseAlreadyActive {
            workspace: workspace_name.to_string(),
        }
        .into()),
        None => {
            acquire_task_lease(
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

fn build_local_retrieval_packet(
    repo_root: &Path,
    task_id: &str,
    local_intent: &str,
) -> Result<LocalRetrievalPacket> {
    let task = load_task(repo_root, task_id)?;
    Ok(LocalRetrievalPacket {
        task_id: task.id,
        task_title: task.title,
        task_description: task.description,
        workspace: task.jj.workspace,
        task_change_id: task.jj.change_id,
        local_intent: local_intent.trim().to_string(),
        seed_files: Vec::new(),
        seed_symbols: Vec::new(),
        context_refs: task.context.refs,
        context_guidance: task.context.guidance,
        planned_work: task.planned_work,
    })
}

pub fn start_do_state(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    description: &str,
) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name);
    let state = LocalRuntimeState {
        workspace: workspace_name.to_string(),
        task_id: task_id.to_string(),
        mode: LocalMode::Do,
        description: description.trim().to_string(),
        started_at: now_rfc3339(),
        try_origin_commit_id: String::new(),
    };
    write_local_state(&state_path, &state)?;
    sync_task_jj_binding(repo_root, workspace_name, task_id)?;
    inspect_local_state(repo_root, workspace_name)
}

pub fn start_try_state(
    repo_root: &Path,
    workspace_name: &str,
    task_id: &str,
    description: &str,
    origin_commit_id: &str,
) -> Result<LocalStatusResult> {
    ensure_local_runtime_dir(repo_root)?;
    let state_path = local_state_path(repo_root, workspace_name);
    let state = LocalRuntimeState {
        workspace: workspace_name.to_string(),
        task_id: task_id.to_string(),
        mode: LocalMode::Try,
        description: description.trim().to_string(),
        started_at: now_rfc3339(),
        try_origin_commit_id: origin_commit_id.to_string(),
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
        task_id: state.task_id.clone(),
        workspace: state.workspace.clone(),
        description: state.description.clone(),
        origin_commit_id: state.try_origin_commit_id.clone(),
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
        &archived.task_id,
        &archived.workspace,
        &archived.description,
        &archived.origin_commit_id,
        &archived.change_id,
        &archived.commit_id,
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
                ensure_task_lease(
                    repo_root,
                    workspace_name,
                    &workspace_root,
                    &active_task_id,
                    &archived.description,
                    LocalMode::Do,
                )?;
                promote_archived_try(repo_root, workspace_name, &archived)?;
                write_task_file(&latest_task)?;
                let local_status = start_do_state(
                    repo_root,
                    workspace_name,
                    &active_task_id,
                    &archived.description,
                )?;
                let retrieval_packet = build_local_retrieval_packet(
                    repo_root,
                    &active_task_id,
                    &archived.description,
                )?;
                return Ok(DoCommandResult {
                    message: "Promoted archived try into active do".to_string(),
                    archived_try: None,
                    retrieval_packet,
                    local_status,
                });
            }

            let description = description.unwrap_or_default();
            ensure_task_lease(
                repo_root,
                workspace_name,
                &workspace_root,
                &active_task_id,
                description,
                LocalMode::Do,
            )?;
            let local_status =
                start_do_state(repo_root, workspace_name, &active_task_id, description)?;
            let retrieval_packet =
                build_local_retrieval_packet(repo_root, &active_task_id, description)?;
            Ok(DoCommandResult {
                message: "Started active do".to_string(),
                archived_try: None,
                retrieval_packet,
                local_status,
            })
        }
        Some(state) if state.mode == LocalMode::Do => Err(TaskStateError::ActiveLocalDo {
            workspace: workspace_name.to_string(),
        }
        .into()),
        Some(state) => {
            if use_current_try {
                let local_status = start_do_state(
                    repo_root,
                    workspace_name,
                    &active_task_id,
                    &state.description,
                )?;
                let retrieval_packet =
                    build_local_retrieval_packet(repo_root, &active_task_id, &state.description)?;
                return Ok(DoCommandResult {
                    message: "Promoted current try into active do".to_string(),
                    archived_try: None,
                    retrieval_packet,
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
                let local_status = start_do_state(
                    repo_root,
                    workspace_name,
                    &active_task_id,
                    &archived.description,
                )?;
                let archived_current = persist_archived_try(repo_root, &archived_current)?;
                let retrieval_packet = build_local_retrieval_packet(
                    repo_root,
                    &active_task_id,
                    &archived.description,
                )?;
                return Ok(DoCommandResult {
                    message: "Promoted archived try into active do".to_string(),
                    archived_try: Some(archived_current),
                    retrieval_packet,
                    local_status,
                });
            }

            let description = description.unwrap_or_default();
            let latest_task = load_task(repo_root, &active_task_id)?;
            jj_new_change(
                &workspace_root,
                &state.try_origin_commit_id,
                Some(description),
            )?;
            write_task_file(&latest_task)?;
            let local_status =
                start_do_state(repo_root, workspace_name, &active_task_id, description)?;
            let archived_current = persist_archived_try(repo_root, &archived_current)?;
            let retrieval_packet =
                build_local_retrieval_packet(repo_root, &active_task_id, description)?;
            Ok(DoCommandResult {
                message: "Started active do from try origin".to_string(),
                archived_try: Some(archived_current),
                retrieval_packet,
                local_status,
            })
        }
    }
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
            ensure_task_lease(
                repo_root,
                workspace_name,
                &workspace_root,
                &active_task_id,
                description,
                LocalMode::Try,
            )?;
            let origin_commit_id = current_jj_commit_id_in(&workspace_root)?;
            jj_new_change(&workspace_root, &origin_commit_id, Some(description))?;
            let local_status = start_try_state(
                repo_root,
                workspace_name,
                &active_task_id,
                description,
                &origin_commit_id,
            )?;
            Ok(TryCommandResult {
                message: "Started try set".to_string(),
                archived_try: None,
                local_status,
            })
        }
        Some(state) if state.mode == LocalMode::Do => {
            let latest_task = load_task(repo_root, &active_task_id)?;
            let origin_commit_id = current_jj_commit_id_in(&workspace_root)?;
            jj_new_change(&workspace_root, &origin_commit_id, Some(description))?;
            write_task_file(&latest_task)?;
            let local_status = start_try_state(
                repo_root,
                workspace_name,
                &active_task_id,
                description,
                &origin_commit_id,
            )?;
            Ok(TryCommandResult {
                message: "Switched from active do into try mode".to_string(),
                archived_try: None,
                local_status,
            })
        }
        Some(state) => {
            let archived_try = capture_active_try(repo_root, &state)?;
            let latest_task = load_task(repo_root, &active_task_id)?;
            jj_new_change(
                &workspace_root,
                &state.try_origin_commit_id,
                Some(description),
            )?;
            write_task_file(&latest_task)?;
            let local_status = start_try_state(
                repo_root,
                workspace_name,
                &active_task_id,
                description,
                &state.try_origin_commit_id,
            )?;
            let archived_try = persist_archived_try(repo_root, &archived_try)?;
            Ok(TryCommandResult {
                message: "Started next try from shared origin".to_string(),
                archived_try: Some(archived_try),
                local_status,
            })
        }
    }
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

    let lease = inspect_lease(repo_root, workspace_name)?;
    let Some(_lease) = lease.lease else {
        return Err(TaskStateError::NoActiveLease {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    if !lease.signature_valid || !lease.writes_authorized {
        return Err(TaskStateError::InvalidLeaseSignature {
            workspace: workspace_name.to_string(),
        }
        .into());
    }

    let checkpoint = append_do_checkpoint(
        repo_root,
        workspace_name,
        &state.task_id,
        &state.description,
    )?;
    let local_status = clear_local_runtime(repo_root, workspace_name)?;
    let lease_status = clear_execution_authorization(repo_root, workspace_name)?;
    Ok(DoneCommandResult {
        checkpoint,
        local_status,
        lease_status,
    })
}
