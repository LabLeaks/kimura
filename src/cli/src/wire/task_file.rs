/**
@module KIMURA.SUBSTRATE.WIRE.TASK_FILE
Defines the on-disk DTO boundary for durable task files, including future task-owned `work` and `review` fields, and execution history fields, while the planned freeze boundary moves to first start.
*/
// @fileimplements KIMURA.SUBSTRATE.WIRE.TASK_FILE
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::{
    AcceptanceItem, AcceptanceKind, AcceptanceStatus, ArchivedTryState, CheckState, CloseoutState,
    DoCheckpoint, JjBinding, RedoableUndoneDoState, TaskContext, TaskFile, TaskLaunchConfig,
    TaskStatus,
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
    #[serde(default)]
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
pub struct CheckStateDto {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub digest: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub checked_at: String,
}

impl From<CheckStateDto> for CheckState {
    fn from(value: CheckStateDto) -> Self {
        Self {
            digest: value.digest,
            checked_at: value.checked_at,
        }
    }
}

impl From<CheckState> for CheckStateDto {
    fn from(value: CheckState) -> Self {
        Self {
            digest: value.digest,
            checked_at: value.checked_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CloseoutStateDto {
    #[serde(default)]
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
#[serde(default)]
pub struct TaskLaunchConfigDto {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub preset: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub command: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub task_environment_policy: String,
}

impl From<TaskLaunchConfigDto> for TaskLaunchConfig {
    fn from(value: TaskLaunchConfigDto) -> Self {
        Self {
            preset: value.preset,
            command: value.command,
            task_environment_policy: value.task_environment_policy,
        }
    }
}

impl From<TaskLaunchConfig> for TaskLaunchConfigDto {
    fn from(value: TaskLaunchConfig) -> Self {
        Self {
            preset: value.preset,
            command: value.command,
            task_environment_policy: value.task_environment_policy,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DoCheckpointDto {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub workspace: String,
    #[serde(default)]
    pub change_id: String,
    #[serde(default)]
    pub recorded_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RedoableUndoneDoStateDto {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub workspace: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub origin_commit_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub change_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub commit_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cleared_at: String,
}

impl From<RedoableUndoneDoStateDto> for RedoableUndoneDoState {
    fn from(value: RedoableUndoneDoStateDto) -> Self {
        Self {
            id: value.id,
            description: value.description,
            workspace: value.workspace,
            origin_commit_id: value.origin_commit_id,
            change_id: value.change_id,
            commit_id: value.commit_id,
            cleared_at: value.cleared_at,
        }
    }
}

impl From<RedoableUndoneDoState> for RedoableUndoneDoStateDto {
    fn from(value: RedoableUndoneDoState) -> Self {
        Self {
            id: value.id,
            description: value.description,
            workspace: value.workspace,
            origin_commit_id: value.origin_commit_id,
            change_id: value.change_id,
            commit_id: value.commit_id,
            cleared_at: value.cleared_at,
        }
    }
}

impl From<DoCheckpointDto> for DoCheckpoint {
    fn from(value: DoCheckpointDto) -> Self {
        Self {
            id: value.id,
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
            id: value.id,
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
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub parent_node_id: String,
    pub task_id: String,
    pub workspace: String,
    pub description: String,
    pub origin_commit_id: String,
    pub created_at: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub change_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub commit_id: String,
}

impl From<ArchivedTryStateDto> for ArchivedTryState {
    fn from(value: ArchivedTryStateDto) -> Self {
        Self {
            id: value.id,
            parent_node_id: value.parent_node_id,
            task_id: value.task_id,
            workspace: value.workspace,
            description: value.description,
            origin_commit_id: value.origin_commit_id,
            created_at: value.created_at,
            change_id: value.change_id,
            commit_id: value.commit_id,
        }
    }
}

impl From<ArchivedTryState> for ArchivedTryStateDto {
    fn from(value: ArchivedTryState) -> Self {
        Self {
            id: value.id,
            parent_node_id: value.parent_node_id,
            task_id: value.task_id,
            workspace: value.workspace,
            description: value.description,
            origin_commit_id: value.origin_commit_id,
            created_at: value.created_at,
            change_id: value.change_id,
            commit_id: value.commit_id,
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
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub contract_frozen_at: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub forked_from_task: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_forks: bool,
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
    #[serde(default, skip_serializing_if = "task_launch_config_is_empty")]
    pub work: TaskLaunchConfigDto,
    #[serde(default, skip_serializing_if = "task_launch_config_is_empty")]
    pub review: TaskLaunchConfigDto,
    pub context: TaskContextDto,
    pub jj: JjBindingDto,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub do_history: Vec<DoCheckpointDto>,
    #[serde(default)]
    pub redoable_undone_do: RedoableUndoneDoStateDto,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub archived_tries: Vec<ArchivedTryStateDto>,
    #[serde(default)]
    pub check: CheckStateDto,
    pub closeout: CloseoutStateDto,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub acceptance: Vec<AcceptanceItemDto>,
}

impl TaskFileDto {
    pub fn from_contract_snapshot(value: &TaskFile) -> Self {
        Self {
            contract_digest: value.contract_digest.clone(),
            contract_frozen_at: value.contract_frozen_at.clone(),
            forked_from_task: value.forked_from_task.clone(),
            has_forks: false,
            id: value.id.clone(),
            title: value.title.clone(),
            status: TaskStatus::Planned,
            parent_task: value.parent_task.clone(),
            depends_on: value.depends_on.clone(),
            description: value.description.clone(),
            planned_work: value.planned_work.clone(),
            work: value.work.clone().into(),
            review: value.review.clone().into(),
            context: value.context.clone().into(),
            jj: JjBindingDto {
                workspace: value.jj.workspace.clone(),
                ..JjBindingDto::default()
            },
            do_history: Vec::new(),
            redoable_undone_do: RedoableUndoneDoStateDto::default(),
            archived_tries: Vec::new(),
            check: CheckStateDto::default(),
            closeout: CloseoutStateDto::default(),
            acceptance: value
                .acceptance
                .iter()
                .cloned()
                .map(|mut item| {
                    item.status = AcceptanceStatus::Pending;
                    item.into()
                })
                .collect(),
        }
    }

    pub fn into_domain(self, path: PathBuf) -> TaskFile {
        TaskFile {
            path,
            id: self.id,
            contract_digest: self.contract_digest,
            contract_frozen_at: self.contract_frozen_at,
            forked_from_task: self.forked_from_task,
            has_forks: self.has_forks,
            title: self.title,
            status: self.status,
            parent_task: self.parent_task,
            depends_on: self.depends_on,
            description: self.description,
            planned_work: self.planned_work,
            work: self.work.into(),
            review: self.review.into(),
            context: self.context.into(),
            jj: self.jj.into(),
            do_history: self.do_history.into_iter().map(Into::into).collect(),
            redoable_undone_do: self.redoable_undone_do.into(),
            archived_tries: self.archived_tries.into_iter().map(Into::into).collect(),
            check: self.check.into(),
            closeout: self.closeout.into(),
            acceptance: self.acceptance.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<&TaskFile> for TaskFileDto {
    fn from(value: &TaskFile) -> Self {
        Self {
            contract_digest: value.contract_digest.clone(),
            contract_frozen_at: value.contract_frozen_at.clone(),
            forked_from_task: value.forked_from_task.clone(),
            has_forks: value.has_forks,
            id: value.id.clone(),
            title: value.title.clone(),
            status: value.status,
            parent_task: value.parent_task.clone(),
            depends_on: value.depends_on.clone(),
            description: value.description.clone(),
            planned_work: value.planned_work.clone(),
            work: value.work.clone().into(),
            review: value.review.clone().into(),
            context: value.context.clone().into(),
            jj: value.jj.clone().into(),
            do_history: value
                .do_history
                .clone()
                .into_iter()
                .map(Into::into)
                .collect(),
            redoable_undone_do: value.redoable_undone_do.clone().into(),
            archived_tries: value
                .archived_tries
                .clone()
                .into_iter()
                .map(Into::into)
                .collect(),
            check: value.check.clone().into(),
            closeout: value.closeout.clone().into(),
            acceptance: value
                .acceptance
                .clone()
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }
}

fn task_launch_config_is_empty(value: &TaskLaunchConfigDto) -> bool {
    value.preset.trim().is_empty()
        && value.command.trim().is_empty()
        && value.task_environment_policy.trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::TaskLaunchConfigDto;
    use crate::task_types::TaskLaunchConfig;

    // @verifies TASK_LAUNCH.CONFIG.WORK_AND_REVIEW_CAN_REFERENCE_TASK_ENVIRONMENT_POLICY
    #[test]
    fn task_launch_config_roundtrip_preserves_task_environment_policy() {
        let domain = TaskLaunchConfig {
            preset: "shell".to_string(),
            command: String::new(),
            task_environment_policy: "same-machine-work".to_string(),
        };

        let dto: TaskLaunchConfigDto = domain.clone().into();
        assert_eq!(dto.task_environment_policy, "same-machine-work");

        let roundtrip: TaskLaunchConfig = dto.into();
        assert_eq!(roundtrip.task_environment_policy, "same-machine-work");
        assert_eq!(roundtrip.preset, "shell");
    }
}
