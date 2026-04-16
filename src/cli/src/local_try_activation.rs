/**
@module KIMURA.RUNTIME.LOCAL_EXECUTION.TRY_ACTIVATION
Starts try execution from idle, active do, or active try state while preserving archived-try lineage and explicit parent pointers.
*/
// @fileimplements KIMURA.RUNTIME.LOCAL_EXECUTION.TRY_ACTIVATION
use std::path::Path;

use crate::error::Result;
use crate::local::inspect_local_state;
use crate::local_activation::{
    build_try_command_result, ensure_task_open_for_local_execution, format_do_node_id,
    format_try_node_id, next_try_id_for_runtime,
};
use crate::local_execution::{build_local_execution_header, start_try_state};
use crate::local_try_archive::{capture_active_try, persist_archived_try};
use crate::model::{LocalMode, TryCommandResult};
use crate::session_binding::verify_current_session;
use crate::task_history::clear_redoable_undone_do;
use crate::task_store::{load_task, write_task_file};
use crate::vcs::{current_jj_commit_id_in, jj_new_change};
use crate::workspace_discovery::workspace_root_for;
use crate::write_policy::{active_task_id_for_writes, ensure_workspace_write_authorization};

pub fn execute_try(
    repo_root: &Path,
    workspace_name: &str,
    description: &str,
) -> Result<TryCommandResult> {
    let active_task_id = active_task_id_for_writes(repo_root, workspace_name)?;
    ensure_task_open_for_local_execution(repo_root, &active_task_id)?;
    let workspace_root = workspace_root_for(repo_root, workspace_name)?;
    let _credential =
        verify_current_session(repo_root, workspace_name, &workspace_root, &active_task_id)?;
    let local = inspect_local_state(repo_root, workspace_name)?;

    match local.state {
        None => {
            ensure_workspace_write_authorization(
                repo_root,
                workspace_name,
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
            Ok(build_try_command_result(
                "Started try set",
                None,
                execution_header,
                local_status,
            ))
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
            Ok(build_try_command_result(
                "Switched from active do into try mode",
                None,
                execution_header,
                local_status,
            ))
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
            Ok(build_try_command_result(
                "Started next try from current try",
                Some(archived_try),
                execution_header,
                local_status,
            ))
        }
    }
}
