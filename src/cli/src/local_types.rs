/**
@module KIMURA.RUNTIME.LOCAL_EXECUTION.TYPES
Defines local-execution and watcher result types shared between runtime logic and edge rendering.
*/
// @fileimplements KIMURA.RUNTIME.LOCAL_EXECUTION.TYPES
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::task_types::{DoCheckpoint, RedoableUndoneDoState, TaskFile, TryArchiveResult};

#[derive(Debug, Clone, Default)]
pub struct WatchRuntimeState {
    pub scope: String,
    pub pid: u32,
    pub repo_root: String,
    pub poll_interval_ms: u64,
    pub started_at: String,
    pub heartbeat_at: String,
    pub observed_workspaces: Vec<String>,
    pub last_restore_at: String,
    pub last_restore_workspace: String,
    pub last_restore_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum LocalMode {
    #[default]
    Do,
    Try,
}

#[derive(Debug, Clone, Default)]
pub struct ExecutionAuthorizationState {
    pub workspace: String,
    pub workspace_root: String,
    pub task_id: String,
    pub session_id: String,
    pub delegated_from_session_id: String,
    pub mode: LocalMode,
    pub description: String,
    pub authorized_at: String,
    pub signature: String,
}

#[derive(Debug, Clone, Default)]
pub struct LocalRuntimeState {
    pub workspace: String,
    pub task_id: String,
    pub mode: LocalMode,
    pub node_id: String,
    pub parent_node_id: String,
    pub description: String,
    pub started_at: String,
    pub origin_commit_id: String,
}

#[derive(Debug, Clone)]
pub struct ExecutionAuthorizationStatusResult {
    pub workspace: String,
    pub authorization_path: PathBuf,
    pub active_task_id: String,
    pub writes_authorized: bool,
    pub signature_valid: bool,
    pub authorization: Option<ExecutionAuthorizationState>,
}

#[derive(Debug, Clone)]
pub struct WatchStatusResult {
    pub scope: String,
    pub state_path: PathBuf,
    pub stop_path: PathBuf,
    pub running: bool,
    pub stop_requested: bool,
    pub execution_authorization_status: Option<ExecutionAuthorizationStatusResult>,
    pub state: Option<WatchRuntimeState>,
}

#[derive(Debug, Clone)]
pub struct WatchStartResult {
    pub already_running: bool,
    pub status: WatchStatusResult,
}

#[derive(Debug, Clone)]
pub struct WatchStopResult {
    pub stopped: bool,
    pub status: WatchStatusResult,
}

#[derive(Debug, Clone)]
pub struct LocalStatusResult {
    pub workspace: String,
    pub state_path: PathBuf,
    pub active_task_id: String,
    pub state: Option<LocalRuntimeState>,
}

#[derive(Debug, Clone)]
pub struct UndoCommandResult {
    pub undone_do: RedoableUndoneDoState,
    pub local_status: LocalStatusResult,
    pub execution_authorization_status: ExecutionAuthorizationStatusResult,
}

#[derive(Debug, Clone)]
pub struct LocalExecutionHeader {
    pub task_id: String,
    pub task_title: String,
    pub workspace: String,
    pub task_change_id: String,
    pub mode: LocalMode,
    pub local_intent: String,
}

#[derive(Debug, Clone)]
pub struct DoCommandResult {
    pub message: String,
    pub archived_try: Option<TryArchiveResult>,
    pub execution_header: LocalExecutionHeader,
    pub local_status: LocalStatusResult,
}

#[derive(Debug, Clone)]
pub struct TryCommandResult {
    pub message: String,
    pub archived_try: Option<TryArchiveResult>,
    pub execution_header: LocalExecutionHeader,
    pub local_status: LocalStatusResult,
}

#[derive(Debug, Clone)]
pub struct DoneCommandResult {
    pub checkpoint: DoCheckpoint,
    pub local_status: LocalStatusResult,
    pub execution_authorization_status: ExecutionAuthorizationStatusResult,
}

#[derive(Debug, Clone)]
pub struct TaskStartResult {
    pub task: TaskFile,
    pub workspace_root: PathBuf,
    pub session_id: String,
    pub session_credential_path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct TaskPauseResult {
    pub task: TaskFile,
    pub workspace_root: PathBuf,
}
