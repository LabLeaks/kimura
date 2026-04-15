/**
@module KIMURA.SUBSTRATE.WIRE.SUPPORT
Defines support DTOs for rollup records, workspace state, and task-id sequencing beneath the substrate wire layer.
*/
// @fileimplements KIMURA.SUBSTRATE.WIRE.SUPPORT
use serde::{Deserialize, Serialize};

use crate::model::RollupRecord;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RollupRecordDto {
    pub id: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub task_ids: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub target_task_id: String,
    pub base_revision: String,
    pub result_change_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub result_commit_id: String,
    pub workspace: String,
    pub workspace_root: String,
    pub created_at: String,
}

impl From<RollupRecordDto> for RollupRecord {
    fn from(value: RollupRecordDto) -> Self {
        Self {
            id: value.id,
            task_ids: value.task_ids,
            target_task_id: value.target_task_id,
            base_revision: value.base_revision,
            result_change_id: value.result_change_id,
            result_commit_id: value.result_commit_id,
            workspace: value.workspace,
            workspace_root: value.workspace_root,
            created_at: value.created_at,
        }
    }
}

impl From<&RollupRecord> for RollupRecordDto {
    fn from(value: &RollupRecord) -> Self {
        Self {
            id: value.id.clone(),
            task_ids: value.task_ids.clone(),
            target_task_id: value.target_task_id.clone(),
            base_revision: value.base_revision.clone(),
            result_change_id: value.result_change_id.clone(),
            result_commit_id: value.result_commit_id.clone(),
            workspace: value.workspace.clone(),
            workspace_root: value.workspace_root.clone(),
            created_at: value.created_at.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WorkspaceStateDto {
    pub task_id: String,
    pub paused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskIdStateDto {
    pub next_id: usize,
}
