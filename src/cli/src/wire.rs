use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::{
    AcceptanceItem, AcceptanceKind, AcceptanceStatus, ArchivedTryState, CloseoutState,
    DoCheckpoint, JjBinding, LeaseRuntimeState, LocalMode, LocalRuntimeState, TaskContext,
    TaskFile, TaskStatus, WatchRuntimeState,
};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AcceptanceItemDto {
    #[serde(default)]
    pub id: String,
    #[serde(default, rename = "type")]
    pub item_type: AcceptanceKind,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub command: String,
    #[serde(default, alias = "auditor_profile")]
    pub reviewer_profile: String,
    #[serde(default)]
    pub status: AcceptanceStatus,
}

impl From<AcceptanceItemDto> for AcceptanceItem {
    fn from(value: AcceptanceItemDto) -> Self {
        Self {
            id: value.id,
            item_type: value.item_type,
            description: value.description,
            command: value.command,
            reviewer_profile: value.reviewer_profile,
            status: value.status,
        }
    }
}

impl From<AcceptanceItem> for AcceptanceItemDto {
    fn from(value: AcceptanceItem) -> Self {
        Self {
            id: value.id,
            item_type: value.item_type,
            description: value.description,
            command: value.command,
            reviewer_profile: value.reviewer_profile,
            status: value.status,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CloseoutStateDto {
    #[serde(default, alias = "closed_at")]
    pub accepted_at: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub archived_at: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rolled_up_at: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rollup_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub canceled_at: String,
    #[serde(default)]
    pub landed: bool,
    #[serde(default)]
    pub notes: String,
}

impl From<CloseoutStateDto> for CloseoutState {
    fn from(value: CloseoutStateDto) -> Self {
        Self {
            accepted_at: value.accepted_at,
            archived_at: value.archived_at,
            rolled_up_at: value.rolled_up_at,
            rollup_id: value.rollup_id,
            canceled_at: value.canceled_at,
            landed: value.landed,
            notes: value.notes,
        }
    }
}

impl From<CloseoutState> for CloseoutStateDto {
    fn from(value: CloseoutState) -> Self {
        Self {
            accepted_at: value.accepted_at,
            archived_at: value.archived_at,
            rolled_up_at: value.rolled_up_at,
            rollup_id: value.rollup_id,
            canceled_at: value.canceled_at,
            landed: value.landed,
            notes: value.notes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TaskContextDto {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guidance: Vec<String>,
}

impl From<TaskContextDto> for TaskContext {
    fn from(value: TaskContextDto) -> Self {
        Self {
            refs: value.refs,
            guidance: value.guidance,
        }
    }
}

impl From<TaskContext> for TaskContextDto {
    fn from(value: TaskContext) -> Self {
        Self {
            refs: value.refs,
            guidance: value.guidance,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DoCheckpointDto {
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub workspace: String,
    #[serde(default)]
    pub change_id: String,
    #[serde(default)]
    pub recorded_at: String,
}

impl From<DoCheckpointDto> for DoCheckpoint {
    fn from(value: DoCheckpointDto) -> Self {
        Self {
            description: value.description,
            workspace: value.workspace,
            change_id: value.change_id,
            recorded_at: value.recorded_at,
        }
    }
}

impl From<DoCheckpoint> for DoCheckpointDto {
    fn from(value: DoCheckpoint) -> Self {
        Self {
            description: value.description,
            workspace: value.workspace,
            change_id: value.change_id,
            recorded_at: value.recorded_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ArchivedTryStateDto {
    pub id: String,
    pub task_id: String,
    pub workspace: String,
    pub description: String,
    pub origin_commit_id: String,
    pub created_at: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub change_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub commit_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub patch_file: String,
}

impl From<ArchivedTryStateDto> for ArchivedTryState {
    fn from(value: ArchivedTryStateDto) -> Self {
        Self {
            id: value.id,
            task_id: value.task_id,
            workspace: value.workspace,
            description: value.description,
            origin_commit_id: value.origin_commit_id,
            created_at: value.created_at,
            change_id: value.change_id,
            commit_id: value.commit_id,
            patch_file: value.patch_file,
        }
    }
}

impl From<ArchivedTryState> for ArchivedTryStateDto {
    fn from(value: ArchivedTryState) -> Self {
        Self {
            id: value.id,
            task_id: value.task_id,
            workspace: value.workspace,
            description: value.description,
            origin_commit_id: value.origin_commit_id,
            created_at: value.created_at,
            change_id: value.change_id,
            commit_id: value.commit_id,
            patch_file: value.patch_file,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JjBindingDto {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub change_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub workspace: String,
}

impl From<JjBindingDto> for JjBinding {
    fn from(value: JjBindingDto) -> Self {
        Self {
            change_id: value.change_id,
            workspace: value.workspace,
        }
    }
}

impl From<JjBinding> for JjBindingDto {
    fn from(value: JjBinding) -> Self {
        Self {
            change_id: value.change_id,
            workspace: value.workspace,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskFileDto {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub contract_digest: String,
    pub id: String,
    pub title: String,
    pub status: TaskStatus,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub parent_task: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub planned_work: Vec<String>,
    pub context: TaskContextDto,
    pub jj: JjBindingDto,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub do_history: Vec<DoCheckpointDto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub archived_tries: Vec<ArchivedTryStateDto>,
    pub closeout: CloseoutStateDto,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub acceptance: Vec<AcceptanceItemDto>,
}

impl TaskFileDto {
    pub fn into_domain(self, path: PathBuf) -> TaskFile {
        TaskFile {
            path,
            id: self.id,
            contract_digest: self.contract_digest,
            title: self.title,
            status: self.status,
            parent_task: self.parent_task,
            depends_on: self.depends_on,
            description: self.description,
            planned_work: self.planned_work,
            context: self.context.into(),
            jj: self.jj.into(),
            do_history: self.do_history.into_iter().map(Into::into).collect(),
            archived_tries: self.archived_tries.into_iter().map(Into::into).collect(),
            closeout: self.closeout.into(),
            acceptance: self.acceptance.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<&TaskFile> for TaskFileDto {
    fn from(value: &TaskFile) -> Self {
        Self {
            contract_digest: value.contract_digest.clone(),
            id: value.id.clone(),
            title: value.title.clone(),
            status: value.status,
            parent_task: value.parent_task.clone(),
            depends_on: value.depends_on.clone(),
            description: value.description.clone(),
            planned_work: value.planned_work.clone(),
            context: value.context.clone().into(),
            jj: value.jj.clone().into(),
            do_history: value.do_history.clone().into_iter().map(Into::into).collect(),
            archived_tries: value.archived_tries.clone().into_iter().map(Into::into).collect(),
            closeout: value.closeout.clone().into(),
            acceptance: value.acceptance.clone().into_iter().map(Into::into).collect(),
        }
    }
}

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
    pub task_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub acquired_at: String,
}

impl From<LeaseRuntimeStateDto> for LeaseRuntimeState {
    fn from(value: LeaseRuntimeStateDto) -> Self {
        Self {
            workspace: value.workspace,
            task_id: value.task_id,
            description: value.description,
            acquired_at: value.acquired_at,
        }
    }
}

impl From<&LeaseRuntimeState> for LeaseRuntimeStateDto {
    fn from(value: &LeaseRuntimeState) -> Self {
        Self {
            workspace: value.workspace.clone(),
            task_id: value.task_id.clone(),
            description: value.description.clone(),
            acquired_at: value.acquired_at.clone(),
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
