/**
@module KIMURA.SUBSTRATE.WIRE.RUNTIME
Defines the on-disk DTO boundary for local runtime, execution authorization, and watcher state.
*/
// @fileimplements KIMURA.SUBSTRATE.WIRE.RUNTIME
use serde::{Deserialize, Serialize};

use crate::model::{ExecutionAuthorizationState, LocalMode, LocalRuntimeState, WatchRuntimeState};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WatchRuntimeStateDto {
    pub scope: String,
    pub pid: u32,
    pub repo_root: String,
    pub poll_interval_ms: u64,
    pub started_at: String,
    pub heartbeat_at: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub observed_workspaces: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub last_restore_at: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub last_restore_workspace: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub last_restore_paths: Vec<String>,
}

impl From<WatchRuntimeStateDto> for WatchRuntimeState {
    fn from(value: WatchRuntimeStateDto) -> Self {
        Self {
            scope: value.scope,
            pid: value.pid,
            repo_root: value.repo_root,
            poll_interval_ms: value.poll_interval_ms,
            started_at: value.started_at,
            heartbeat_at: value.heartbeat_at,
            observed_workspaces: value.observed_workspaces,
            last_restore_at: value.last_restore_at,
            last_restore_workspace: value.last_restore_workspace,
            last_restore_paths: value.last_restore_paths,
        }
    }
}

impl From<&WatchRuntimeState> for WatchRuntimeStateDto {
    fn from(value: &WatchRuntimeState) -> Self {
        Self {
            scope: value.scope.clone(),
            pid: value.pid,
            repo_root: value.repo_root.clone(),
            poll_interval_ms: value.poll_interval_ms,
            started_at: value.started_at.clone(),
            heartbeat_at: value.heartbeat_at.clone(),
            observed_workspaces: value.observed_workspaces.clone(),
            last_restore_at: value.last_restore_at.clone(),
            last_restore_workspace: value.last_restore_workspace.clone(),
            last_restore_paths: value.last_restore_paths.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ExecutionAuthorizationStateDto {
    pub workspace: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub workspace_root: String,
    pub task_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub session_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub delegated_from_session_id: String,
    pub mode: LocalMode,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub authorized_at: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub signature: String,
}

impl From<ExecutionAuthorizationStateDto> for ExecutionAuthorizationState {
    fn from(value: ExecutionAuthorizationStateDto) -> Self {
        Self {
            workspace: value.workspace,
            workspace_root: value.workspace_root,
            task_id: value.task_id,
            session_id: value.session_id,
            delegated_from_session_id: value.delegated_from_session_id,
            mode: value.mode,
            description: value.description,
            authorized_at: value.authorized_at,
            signature: value.signature,
        }
    }
}

impl From<&ExecutionAuthorizationState> for ExecutionAuthorizationStateDto {
    fn from(value: &ExecutionAuthorizationState) -> Self {
        Self {
            workspace: value.workspace.clone(),
            workspace_root: value.workspace_root.clone(),
            task_id: value.task_id.clone(),
            session_id: value.session_id.clone(),
            delegated_from_session_id: value.delegated_from_session_id.clone(),
            mode: value.mode.clone(),
            description: value.description.clone(),
            authorized_at: value.authorized_at.clone(),
            signature: value.signature.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LocalRuntimeStateDto {
    pub workspace: String,
    pub task_id: String,
    pub mode: LocalMode,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub node_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub parent_node_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub started_at: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub origin_commit_id: String,
}

impl From<LocalRuntimeStateDto> for LocalRuntimeState {
    fn from(value: LocalRuntimeStateDto) -> Self {
        Self {
            workspace: value.workspace,
            task_id: value.task_id,
            mode: value.mode,
            node_id: value.node_id,
            parent_node_id: value.parent_node_id,
            description: value.description,
            started_at: value.started_at,
            origin_commit_id: value.origin_commit_id,
        }
    }
}

impl From<&LocalRuntimeState> for LocalRuntimeStateDto {
    fn from(value: &LocalRuntimeState) -> Self {
        Self {
            workspace: value.workspace.clone(),
            task_id: value.task_id.clone(),
            mode: value.mode.clone(),
            node_id: value.node_id.clone(),
            parent_node_id: value.parent_node_id.clone(),
            description: value.description.clone(),
            started_at: value.started_at.clone(),
            origin_commit_id: value.origin_commit_id.clone(),
        }
    }
}
