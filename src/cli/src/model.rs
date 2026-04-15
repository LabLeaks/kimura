/**
@module KIMURA.SHARED.MODEL
Collects shared public type exports so edge, runtime, domain, and substrate modules can share a stable type surface.
*/
// @implements KIMURA.SHARED.MODEL
#[derive(Debug, Clone)]
pub struct KimuraConfig {
    pub tasks_directory: String,
    pub template_directory: String,
    pub default_template: String,
    #[allow(dead_code)]
    pub rollup_base: String,
    pub default_watch_poll_ms: u64,
    pub canonical_refs: Vec<String>,
    pub default_reviewer_profile: String,
    pub artifact_directory: String,
}
pub use crate::acceptance_types::{
    AcceptResult, AcceptanceItem, AcceptanceKind, AcceptanceStatus, CheckResult, ReviewPacket,
    ReviewVerdict,
};
pub use crate::local_types::{
    DoCommandResult, DoneCommandResult, ExecutionAuthorizationState,
    ExecutionAuthorizationStatusResult, LocalExecutionHeader, LocalMode, LocalRuntimeState,
    LocalStatusResult, TaskPauseResult, TaskStartResult, TryCommandResult, UndoCommandResult,
    WatchRuntimeState, WatchStartResult, WatchStatusResult, WatchStopResult,
};
pub use crate::task_types::{
    ArchivedTryState, CancelResult, CheckState, CloseoutState, DoCheckpoint, JjBinding,
    RedoableUndoneDoState, RollupRecord, RollupResult, TaskContext, TaskFile, TaskForkResult,
    TaskStatus, TryArchiveResult,
};
