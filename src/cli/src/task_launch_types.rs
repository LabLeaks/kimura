/*
@module KIMURA.RUNTIME.TASK_LAUNCH.TYPES
Will own the shared launch-context and launch-result types that separate ordinary task lifecycle activation from launched work and review commands.
*/
// @fileimplements KIMURA.RUNTIME.TASK_LAUNCH.TYPES
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::local_types::TaskStartResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskLaunchSurface {
    Work,
    Review,
}

impl TaskLaunchSurface {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Work => "work",
            Self::Review => "review",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpawnedLaunchCommand {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct SupervisedCodexSession {
    pub command: SpawnedLaunchCommand,
    pub thread_params: Value,
    pub turn_params: Value,
    pub repo_root: Option<PathBuf>,
    pub review_signing_secret_path: Option<String>,
    pub post_check_task_id: Option<String>,
    pub post_check_review_handoff_task_id: Option<String>,
    pub wire_audit_path: Option<PathBuf>,
    pub auto_approval_execpolicy_exact_amendments: Vec<Vec<String>>,
    pub auto_approval_execpolicy_prefix_amendments: Vec<Vec<String>>,
}

#[derive(Debug, Clone)]
pub enum TaskLaunchAction {
    SpawnCommand(SpawnedLaunchCommand),
    RunCodexSession(Box<SupervisedCodexSession>),
}

#[derive(Debug, Clone)]
pub enum TaskLaunchKind {
    Preset(String),
    Command,
}

#[derive(Debug, Clone)]
pub struct TaskLaunchResult {
    pub surface: TaskLaunchSurface,
    pub activation: TaskStartResult,
    pub launch: TaskLaunchKind,
    pub action: TaskLaunchAction,
}
