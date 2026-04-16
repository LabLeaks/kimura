/**
@module KIMURA.RUNTIME.LOCAL_EXECUTION.DO_ACTIVATION
Starts do execution, including idle activation, current-try promotion, and archived-try promotion into the active do path.
*/
// @fileimplements KIMURA.RUNTIME.LOCAL_EXECUTION.DO_ACTIVATION
use std::path::Path;

use crate::error::{Result, TaskStateError};
use crate::local::inspect_local_state;
use crate::local_activation::{build_do_command_result, ensure_task_open_for_local_execution};
use crate::local_execution::{build_local_execution_header, start_do_state};
use crate::local_try_archive::{
    capture_active_try, ensure_archived_try_matches_active_task, load_archived_try,
    persist_archived_try, promote_archived_try, PendingArchivedTry,
};
use crate::model::{DoCommandResult, LocalMode, LocalRuntimeState, TryArchiveResult};
use crate::session_binding::verify_current_session;
use crate::task_history::{clear_redoable_undone_do, next_do_id};
use crate::task_store::{load_task, write_task_file};
use crate::vcs::{current_jj_commit_id_in, jj_describe_change, jj_new_change};
use crate::workspace_discovery::workspace_root_for;
use crate::write_policy::{active_task_id_for_writes, ensure_workspace_write_authorization};

struct DoTransition<'a> {
    task_id: &'a str,
    do_id: &'a str,
    description: &'a str,
    origin_commit_id: &'a str,
    message: &'a str,
    archived_try: Option<TryArchiveResult>,
}

fn finish_do_transition(
    repo_root: &Path,
    workspace_name: &str,
    transition: DoTransition<'_>,
) -> Result<DoCommandResult> {
    let local_status = start_do_state(
        repo_root,
        workspace_name,
        transition.task_id,
        transition.do_id,
        transition.description,
        transition.origin_commit_id,
    )?;
    clear_redoable_undone_do(repo_root, transition.task_id)?;
    let execution_header = build_local_execution_header(
        repo_root,
        transition.task_id,
        LocalMode::Do,
        transition.description,
    )?;
    Ok(build_do_command_result(
        transition.message,
        transition.archived_try,
        execution_header,
        local_status,
    ))
}

fn execute_do_from_idle(
    repo_root: &Path,
    workspace_name: &str,
    active_task_id: &str,
    workspace_root: &Path,
    archived_try_id: Option<&str>,
    description: Option<&str>,
) -> Result<DoCommandResult> {
    if let Some(archived_try_id) = archived_try_id {
        let latest_task = load_task(repo_root, active_task_id)?;
        let archived = load_archived_try(repo_root, active_task_id, archived_try_id)?;
        ensure_archived_try_matches_active_task(&archived, active_task_id)?;
        ensure_workspace_write_authorization(
            repo_root,
            workspace_name,
            active_task_id,
            &archived.description,
            LocalMode::Do,
        )?;
        promote_archived_try(repo_root, workspace_name, &archived)?;
        write_task_file(&latest_task)?;
        let do_id = next_do_id(repo_root, active_task_id)?;
        return finish_do_transition(
            repo_root,
            workspace_name,
            DoTransition {
                task_id: active_task_id,
                do_id: &do_id,
                description: &archived.description,
                origin_commit_id: &archived.origin_commit_id,
                message: "Promoted archived try into active do",
                archived_try: None,
            },
        );
    }

    let description = description.unwrap_or_default();
    ensure_workspace_write_authorization(
        repo_root,
        workspace_name,
        active_task_id,
        description,
        LocalMode::Do,
    )?;
    jj_describe_change(workspace_root, description)?;
    let do_id = next_do_id(repo_root, active_task_id)?;
    let origin_commit_id = current_jj_commit_id_in(workspace_root)?;
    finish_do_transition(
        repo_root,
        workspace_name,
        DoTransition {
            task_id: active_task_id,
            do_id: &do_id,
            description,
            origin_commit_id: &origin_commit_id,
            message: "Started active do",
            archived_try: None,
        },
    )
}

fn promote_current_try_into_do(
    repo_root: &Path,
    workspace_name: &str,
    active_task_id: &str,
    state: &LocalRuntimeState,
) -> Result<DoCommandResult> {
    let do_id = next_do_id(repo_root, active_task_id)?;
    finish_do_transition(
        repo_root,
        workspace_name,
        DoTransition {
            task_id: active_task_id,
            do_id: &do_id,
            description: &state.description,
            origin_commit_id: &state.origin_commit_id,
            message: "Promoted current try into active do",
            archived_try: None,
        },
    )
}

fn promote_archived_try_over_current_try(
    repo_root: &Path,
    workspace_name: &str,
    active_task_id: &str,
    archived_try_id: &str,
    archived_current: PendingArchivedTry,
) -> Result<DoCommandResult> {
    let latest_task = load_task(repo_root, active_task_id)?;
    let archived = load_archived_try(repo_root, active_task_id, archived_try_id)?;
    ensure_archived_try_matches_active_task(&archived, active_task_id)?;
    promote_archived_try(repo_root, workspace_name, &archived)?;
    write_task_file(&latest_task)?;
    let do_id = next_do_id(repo_root, active_task_id)?;
    let archived_current = persist_archived_try(repo_root, &archived_current)?;
    finish_do_transition(
        repo_root,
        workspace_name,
        DoTransition {
            task_id: active_task_id,
            do_id: &do_id,
            description: &archived.description,
            origin_commit_id: &archived.origin_commit_id,
            message: "Promoted archived try into active do",
            archived_try: Some(archived_current),
        },
    )
}

fn start_do_from_try_origin(
    repo_root: &Path,
    workspace_name: &str,
    active_task_id: &str,
    workspace_root: &Path,
    state: &LocalRuntimeState,
    description: &str,
    archived_current: PendingArchivedTry,
) -> Result<DoCommandResult> {
    let latest_task = load_task(repo_root, active_task_id)?;
    jj_new_change(workspace_root, &state.origin_commit_id, Some(description))?;
    write_task_file(&latest_task)?;
    let do_id = next_do_id(repo_root, active_task_id)?;
    let archived_current = persist_archived_try(repo_root, &archived_current)?;
    finish_do_transition(
        repo_root,
        workspace_name,
        DoTransition {
            task_id: active_task_id,
            do_id: &do_id,
            description,
            origin_commit_id: &state.origin_commit_id,
            message: "Started active do from try origin",
            archived_try: Some(archived_current),
        },
    )
}

pub fn execute_do(
    repo_root: &Path,
    workspace_name: &str,
    use_current_try: bool,
    archived_try_id: Option<&str>,
    description: Option<&str>,
) -> Result<DoCommandResult> {
    let active_task_id = active_task_id_for_writes(repo_root, workspace_name)?;
    ensure_task_open_for_local_execution(repo_root, &active_task_id)?;
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let _credential =
        verify_current_session(repo_root, workspace_name, &workspace_root, &active_task_id)?;
    let local = inspect_local_state(repo_root, workspace_name)?;

    match local.state {
        None => {
            if use_current_try {
                return Err(TaskStateError::NoActiveTry {
                    workspace: workspace_name.to_string(),
                }
                .into());
            }
            execute_do_from_idle(
                repo_root,
                workspace_name,
                &active_task_id,
                &workspace_root,
                archived_try_id,
                description,
            )
        }
        Some(state) if state.mode == LocalMode::Do => Err(TaskStateError::ActiveLocalDo {
            workspace: workspace_name.to_string(),
        }
        .into()),
        Some(state) => {
            if use_current_try {
                return promote_current_try_into_do(
                    repo_root,
                    workspace_name,
                    &active_task_id,
                    &state,
                );
            }

            let archived_current = capture_active_try(repo_root, &state)?;
            if let Some(archived_try_id) = archived_try_id {
                return promote_archived_try_over_current_try(
                    repo_root,
                    workspace_name,
                    &active_task_id,
                    archived_try_id,
                    archived_current,
                );
            }

            let description = description.unwrap_or_default();
            start_do_from_try_origin(
                repo_root,
                workspace_name,
                &active_task_id,
                &workspace_root,
                &state,
                description,
                archived_current,
            )
        }
    }
}
