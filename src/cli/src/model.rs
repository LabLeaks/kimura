use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct TjjConfig {
    pub tasks_directory: String,
    pub template_directory: String,
    pub default_template: String,
    #[allow(dead_code)]
    pub rollup_base: String,
    pub protected_paths: Vec<String>,
    pub ignored_paths: Vec<String>,
    pub default_watch_poll_ms: u64,
    pub canonical_refs: Vec<String>,
    pub default_reviewer_profile: String,
    pub artifact_directory: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AcceptanceItem {
    #[serde(default)]
    pub id: String,
    #[serde(default, rename = "type")]
    pub item_type: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    #[serde(alias = "auditor_profile")]
    pub reviewer_profile: String,
    #[serde(default)]
    pub status: String,
}

impl AcceptanceItem {
    pub fn kind(&self) -> &'static str {
        match self.item_type.as_str() {
            "programmatic" | "check" => "check",
            "audited" | "review" => "review",
            _ => "unknown",
        }
    }

    pub fn is_check(&self) -> bool {
        self.kind() == "check"
    }

    pub fn is_review(&self) -> bool {
        self.kind() == "review"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CloseoutState {
    #[serde(default)]
    pub closed_at: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub archived_at: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rolled_up_at: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rollup_id: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub canceled_at: String,
    #[serde(default)]
    pub landed: bool,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TaskContext {
    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<String>,
    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub guidance: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DoCheckpoint {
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
#[serde(default)]
pub struct ArchivedTryState {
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JjBinding {
    #[serde(default)]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub change_id: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub workspace: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskFile {
    #[serde(skip)]
    pub path: PathBuf,
    pub id: String,
    #[serde(default)]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub contract_digest: String,
    pub title: String,
    pub status: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub parent_task: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub planned_work: Vec<String>,
    pub context: TaskContext,
    pub jj: JjBinding,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub do_history: Vec<DoCheckpoint>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub archived_tries: Vec<ArchivedTryState>,
    pub closeout: CloseoutState,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub acceptance: Vec<AcceptanceItem>,
}

#[derive(Debug, Clone)]
pub struct CheckResult {
    pub task_id: String,
    pub passed_checks: Vec<String>,
    pub failed_checks: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CloseResult {
    pub task_id: String,
    pub closed: bool,
    pub note: String,
    pub passed_checks: Vec<String>,
    pub failed_checks: Vec<String>,
    pub pending_reviews: Vec<String>,
    pub review_packets: Vec<ReviewPacket>,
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

#[derive(Debug, Clone)]
pub struct ReviewPacket {
    pub task_id: String,
    pub task_title: String,
    pub task_status: String,
    pub review_id: String,
    pub review_description: String,
    pub reviewer_profile: String,
    pub jj_change_id: String,
    pub git_commit: String,
    pub reviewed_refs: Vec<String>,
    pub context_guidance: Vec<String>,
    pub planned_work: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct SignoffResult {
    pub task_id: String,
    pub task_title: String,
    pub task_status: String,
    pub review_id: String,
    pub review_description: String,
    pub verdict: String,
    pub reviewer_profile: String,
    pub jj_change_id: String,
    pub git_commit: String,
    pub reviewed_refs: Vec<String>,
    pub context_guidance: Vec<String>,
    pub planned_work: Vec<String>,
    pub summary: String,
    pub created_at: String,
    pub artifact_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RollupRecord {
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WatchRuntimeState {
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LeaseRuntimeState {
    pub workspace: String,
    pub task_id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub acquired_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum LocalMode {
    #[default]
    Do,
    Try,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LocalRuntimeState {
    pub workspace: String,
    pub task_id: String,
    pub mode: LocalMode,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub started_at: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub try_origin_commit_id: String,
}

#[derive(Debug, Clone)]
pub struct LeaseStatusResult {
    pub workspace: String,
    pub lease_path: PathBuf,
    pub active_task_id: String,
    pub writes_authorized: bool,
    pub lease: Option<LeaseRuntimeState>,
}

#[derive(Debug, Clone)]
pub struct WatchStatusResult {
    pub workspace: String,
    pub state_path: PathBuf,
    pub stop_path: PathBuf,
    pub running: bool,
    pub stop_requested: bool,
    pub lease_status: LeaseStatusResult,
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
pub struct TryArchiveResult {
    pub try_id: String,
    pub change_id: String,
    pub commit_id: String,
}

#[derive(Debug, Clone)]
pub struct LocalRetrievalPacket {
    pub task_id: String,
    pub task_title: String,
    pub task_description: String,
    pub workspace: String,
    pub task_change_id: String,
    pub local_intent: String,
    pub seed_files: Vec<String>,
    pub seed_symbols: Vec<String>,
    pub context_refs: Vec<String>,
    pub context_guidance: Vec<String>,
    pub planned_work: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DoCommandResult {
    pub message: String,
    pub archived_try: Option<TryArchiveResult>,
    pub retrieval_packet: LocalRetrievalPacket,
    pub local_status: LocalStatusResult,
}

#[derive(Debug, Clone)]
pub struct TryCommandResult {
    pub message: String,
    pub archived_try: Option<TryArchiveResult>,
    pub local_status: LocalStatusResult,
}

#[derive(Debug, Clone)]
pub struct DoneCommandResult {
    pub checkpoint: DoCheckpoint,
    pub local_status: LocalStatusResult,
    pub lease_status: LeaseStatusResult,
}
