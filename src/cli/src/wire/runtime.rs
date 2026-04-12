use serde::{Deserialize, Serialize};

use crate::model::{LeaseRuntimeState, LocalMode, LocalRuntimeState, WatchRuntimeState};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WatchRuntimeStateDto {
    pub workspace: String,
    pub pid: u32,
    pub repo_root: String,
    pub poll_interval_ms: u64,
    pub started_at: String,
    pub heartbeat_at: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub session_additions: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub session_ignores: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub last_restore_at: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub last_restore_paths: Vec<String>,
}

impl From<WatchRuntimeStateDto> for WatchRuntimeState {
    fn from(value: WatchRuntimeStateDto) -> Self {
        Self {
            workspace: value.workspace,
            pid: value.pid,
            repo_root: value.repo_root,
            poll_interval_ms: value.poll_interval_ms,
            started_at: value.started_at,
            heartbeat_at: value.heartbeat_at,
            session_additions: value.session_additions,
            session_ignores: value.session_ignores,
            last_restore_at: value.last_restore_at,
            last_restore_paths: value.last_restore_paths,
        }
    }
}

impl From<&WatchRuntimeState> for WatchRuntimeStateDto {
    fn from(value: &WatchRuntimeState) -> Self {
        Self {
            workspace: value.workspace.clone(),
            pid: value.pid,
            repo_root: value.repo_root.clone(),
            poll_interval_ms: value.poll_interval_ms,
            started_at: value.started_at.clone(),
            heartbeat_at: value.heartbeat_at.clone(),
            session_additions: value.session_additions.clone(),
            session_ignores: value.session_ignores.clone(),
            last_restore_at: value.last_restore_at.clone(),
            last_restore_paths: value.last_restore_paths.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LeaseRuntimeStateDto {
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

impl From<LeaseRuntimeStateDto> for LeaseRuntimeState {
    fn from(value: LeaseRuntimeStateDto) -> Self {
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

impl From<&LeaseRuntimeState> for LeaseRuntimeStateDto {
    fn from(value: &LeaseRuntimeState) -> Self {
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
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub started_at: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub try_origin_commit_id: String,
}

impl From<LocalRuntimeStateDto> for LocalRuntimeState {
    fn from(value: LocalRuntimeStateDto) -> Self {
        Self {
            workspace: value.workspace,
            task_id: value.task_id,
            mode: value.mode,
            description: value.description,
            started_at: value.started_at,
            try_origin_commit_id: value.try_origin_commit_id,
        }
    }
}

impl From<&LocalRuntimeState> for LocalRuntimeStateDto {
    fn from(value: &LocalRuntimeState) -> Self {
        Self {
            workspace: value.workspace.clone(),
            task_id: value.task_id.clone(),
            mode: value.mode.clone(),
            description: value.description.clone(),
            started_at: value.started_at.clone(),
            try_origin_commit_id: value.try_origin_commit_id.clone(),
        }
    }
}
