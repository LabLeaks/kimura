/**
@module KIMURA.DOMAIN.TASK_TYPES
Defines the core task, history, rollup, lineage, and future task-owned `work` and `review` data types shared across the task domain, with the planned contract freeze point occurring on first start rather than at creation.
*/
// @fileimplements KIMURA.DOMAIN.TASK_TYPES
use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::acceptance_types::AcceptanceItem;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TaskStatus {
    #[default]
    #[serde(rename = "planned")]
    Planned,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "accepted")]
    Accepted,
    #[serde(rename = "rolled_up")]
    RolledUp,
    #[serde(rename = "canceled")]
    Canceled,
}

impl TaskStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Active => "active",
            Self::Accepted => "accepted",
            Self::RolledUp => "rolled_up",
            Self::Canceled => "canceled",
        }
    }
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Default)]
pub struct CloseoutState {
    pub accepted_at: String,
    pub archived_at: String,
    pub rolled_up_at: String,
    pub rollup_id: String,
    pub canceled_at: String,
    pub landed: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Default)]
pub struct CheckState {
    pub digest: String,
    pub checked_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct TaskContext {
    pub refs: Vec<String>,
    pub guidance: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TaskLaunchConfig {
    pub preset: String,
    pub command: String,
    pub task_environment_policy: String,
}

impl TaskLaunchConfig {
    pub fn is_configured(&self) -> bool {
        !self.preset.trim().is_empty() || !self.command.trim().is_empty()
    }

    pub fn has_stored_launch_data(&self) -> bool {
        self.is_configured() || !self.task_environment_policy.trim().is_empty()
    }
}

#[derive(Debug, Clone, Default)]
pub struct DoCheckpoint {
    pub id: String,
    pub description: String,
    pub workspace: String,
    pub change_id: String,
    pub recorded_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct RedoableUndoneDoState {
    pub id: String,
    pub description: String,
    pub workspace: String,
    pub origin_commit_id: String,
    pub change_id: String,
    pub commit_id: String,
    pub cleared_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct ArchivedTryState {
    pub id: String,
    pub parent_node_id: String,
    pub task_id: String,
    pub workspace: String,
    pub description: String,
    pub origin_commit_id: String,
    pub created_at: String,
    pub change_id: String,
    pub commit_id: String,
}

#[derive(Debug, Clone, Default)]
pub struct JjBinding {
    pub change_id: String,
    pub workspace: String,
}

#[derive(Debug, Clone, Default)]
pub struct TaskFile {
    pub path: PathBuf,
    pub id: String,
    pub contract_digest: String,
    pub contract_frozen_at: String,
    pub forked_from_task: String,
    pub has_forks: bool,
    pub title: String,
    pub status: TaskStatus,
    pub parent_task: String,
    pub depends_on: Vec<String>,
    pub description: String,
    pub planned_work: Vec<String>,
    pub context: TaskContext,
    pub work: TaskLaunchConfig,
    pub review: TaskLaunchConfig,
    pub jj: JjBinding,
    pub do_history: Vec<DoCheckpoint>,
    pub redoable_undone_do: RedoableUndoneDoState,
    pub archived_tries: Vec<ArchivedTryState>,
    pub check: CheckState,
    pub closeout: CloseoutState,
    pub acceptance: Vec<AcceptanceItem>,
}

#[derive(Debug, Clone)]
pub struct CancelResult {
    pub task_id: String,
    pub deleted: bool,
    pub archived: bool,
    pub task_path: PathBuf,
    pub archive_path: Option<PathBuf>,
    pub cleared_workspaces: Vec<String>,
    pub cascaded_task_ids: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RollupRecord {
    pub id: String,
    pub task_ids: Vec<String>,
    pub target_task_id: String,
    pub base_revision: String,
    pub result_change_id: String,
    pub result_commit_id: String,
    pub workspace: String,
    pub workspace_root: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct RollupResult {
    pub rollup_id: String,
    pub task_ids: Vec<String>,
    pub target_task_id: Option<String>,
    pub base_revision: String,
    pub result_change_id: String,
    pub result_commit_id: String,
    pub workspace: String,
    pub workspace_root: PathBuf,
    pub record_path: PathBuf,
    pub archived_task_ids: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct TaskForkResult {
    pub source_task_id: String,
    pub task: TaskFile,
    pub workspace_root: PathBuf,
}

#[derive(Debug, Clone)]
pub struct TryArchiveResult {
    pub try_id: String,
    pub change_id: String,
    pub commit_id: String,
}
