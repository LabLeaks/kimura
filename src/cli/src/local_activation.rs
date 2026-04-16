/**
@module KIMURA.RUNTIME.LOCAL_EXECUTION.ACTIVATION
Provides the shared activation helpers and public activation command surface used by the dedicated do-activation and try-activation runtimes.
*/
// @fileimplements KIMURA.RUNTIME.LOCAL_EXECUTION.ACTIVATION
use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::{
    DoCommandResult, LocalExecutionHeader, LocalMode, LocalRuntimeState, LocalStatusResult,
    TaskStatus, TryArchiveResult, TryCommandResult,
};
use crate::task_history::next_try_id;
use crate::task_store::load_task;

pub(crate) fn build_do_command_result(
    message: &str,
    archived_try: Option<TryArchiveResult>,
    execution_header: LocalExecutionHeader,
    local_status: LocalStatusResult,
) -> DoCommandResult {
    DoCommandResult {
        message: message.to_string(),
        archived_try,
        execution_header,
        local_status,
    }
}

pub(crate) fn build_try_command_result(
    message: &str,
    archived_try: Option<TryArchiveResult>,
    execution_header: LocalExecutionHeader,
    local_status: LocalStatusResult,
) -> TryCommandResult {
    TryCommandResult {
        message: message.to_string(),
        archived_try,
        execution_header,
        local_status,
    }
}

pub(crate) fn format_do_node_id(id: &str) -> String {
    format!("do:{id}")
}

pub(crate) fn format_try_node_id(id: &str) -> String {
    format!("try:{id}")
}

fn parse_runtime_logical_id(id: &str, context: &str) -> Result<usize> {
    id.parse::<usize>().map_err(|_| {
        KimuraError::ConfigShape(format!(
            "{context} must be a positive integer string, found `{id}`"
        ))
    })
}

pub(crate) fn next_try_id_for_runtime(
    repo_root: &std::path::Path,
    task_id: &str,
    state: Option<&LocalRuntimeState>,
) -> Result<String> {
    let base = parse_runtime_logical_id(&next_try_id(repo_root, task_id)?, "next archived try id")?;
    let live = state
        .filter(|state| state.mode == LocalMode::Try)
        .map(|state| parse_runtime_logical_id(&state.node_id, "active try node id"))
        .transpose()?
        .unwrap_or(0);
    Ok(std::cmp::max(base, live + 1).to_string())
}

pub(crate) fn ensure_task_open_for_local_execution(
    repo_root: &std::path::Path,
    task_id: &str,
) -> Result<()> {
    let task = load_task(repo_root, task_id)?;
    if task.status == TaskStatus::Accepted {
        return Err(TaskStateError::TaskAcceptedForExecution { task_id: task.id }.into());
    }
    Ok(())
}

pub use crate::local_do_activation::execute_do;
pub use crate::local_try_activation::execute_try;
