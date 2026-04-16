/**
@module KIMURA.EDGE.ERRORS
Defines shared error and state-failure types surfaced across the CLI edge.
*/
// @fileimplements KIMURA.EDGE.ERRORS
use std::path::PathBuf;

use thiserror::Error;

pub type Result<T> = std::result::Result<T, KimuraError>;

#[derive(Debug, Error)]
pub enum TaskStateError {
    #[error("task file not found for id: {task_id}")]
    NotFound { task_id: String },

    #[error("multiple task files found for id: {task_id}")]
    DuplicateId { task_id: String },

    #[error("workspace task id set but task file missing: {task_id}")]
    WorkspaceTaskFileMissing { task_id: String },

    #[error("duplicate rollup task id: {task_id}")]
    DuplicateRollupTask { task_id: String },

    #[error("task {task_id} is not accepted and cannot be rolled up (status: {status})")]
    TaskNotAcceptedForRollup { task_id: String, status: String },

    #[error("task {task_id} has no recorded jj change to roll up")]
    TaskMissingJjChange { task_id: String },

    #[error("task {task_id} has no task workspace home to fork from")]
    TaskMissingWorkspaceForFork { task_id: String },

    #[error("task {task_id} still has live descendant tasks that must be rolled up first: {descendant_ids}")]
    UnrolledDescendants {
        task_id: String,
        descendant_ids: String,
    },

    #[error("rollup selection cannot include ancestor task {ancestor_id} and descendant task {descendant_id} together")]
    RollupSelectionAncestorConflict {
        ancestor_id: String,
        descendant_id: String,
    },

    #[error(
        "rollup selection cannot include multiple tasks from fork lineage {lineage_id}: {task_ids}"
    )]
    RollupSelectionForkLineageConflict {
        lineage_id: String,
        task_ids: String,
    },

    #[error("task {task_id} is a fork source; deleting it with --no-archive requires --force while fork provenance still points to it")]
    ForkSourceNoArchiveRequiresForce { task_id: String },

    #[error("cannot roll accepted descendants into already-accepted parent task {parent_task_id}")]
    RollupIntoAcceptedParent { parent_task_id: String },

    #[error("task contract mutated after start: {task_id}")]
    TaskContractMutated { task_id: String },

    #[error(
        "task {task_id} has live descendant tasks that must be rolled up first: {descendant_ids}"
    )]
    LiveDescendants {
        task_id: String,
        descendant_ids: String,
    },

    #[error("workspace has no active task: {workspace}")]
    WorkspaceHasNoActiveTask { workspace: String },

    #[error(
        "task {task_id} is paused in workspace {workspace}; resume it instead of starting it again"
    )]
    TaskPausedRequiresResume { task_id: String, workspace: String },

    #[error("workspace {workspace} is paused for task {task_id}; resume that task or switch workspaces before starting another one there")]
    WorkspacePausedForAnotherTask { workspace: String, task_id: String },

    #[error("task is not paused: {task_id}")]
    TaskNotPaused { task_id: String },

    #[error("task {task_id} is accepted and cannot run local execution")]
    TaskAcceptedForExecution { task_id: String },

    #[error(
        "task {task_id} has no configured work launcher; this task is human-only for ordinary work"
    )]
    TaskWorkNotConfigured { task_id: String },

    #[error(
        "task {task_id} has no configured review launcher; this task is human-only for review work"
    )]
    TaskReviewNotConfigured { task_id: String },

    #[error("task {task_id} has unsupported {surface} preset: {preset}")]
    UnsupportedTaskLaunchPreset {
        task_id: String,
        surface: String,
        preset: String,
    },

    #[error("task {task_id} has active local execution in workspace {workspace}; close the current do/try before accepting")]
    AcceptWhileLocalExecutionActive { task_id: String, workspace: String },

    #[error("ordinary kimura work sessions may only create child tasks under the current active task; omit `--root` and `--parent`")]
    WorkSessionTaskCreateMustStayInCurrentTaskScope,

    #[error("ordinary kimura work sessions cannot accept task {task_id}; hand off to `kimura task review {task_id}` instead")]
    WorkSessionTaskAcceptBlocked { task_id: String },

    #[error("workspace already has an active local execution authorization: {workspace}")]
    ExecutionAuthorizationAlreadyActive { workspace: String },

    #[error("workspace has no active local execution authorization: {workspace}")]
    NoActiveExecutionAuthorization { workspace: String },

    #[error("workspace requires an active task-workspace session credential: {workspace}")]
    MissingSessionCredential { workspace: String },

    #[error("invalid launched task-workspace session binding: {context}")]
    InvalidSessionBinding { context: String },

    #[error(
        "task-workspace session credential does not match workspace/task context: {workspace}"
    )]
    SessionCredentialMismatch { workspace: String },

    #[error("active task-workspace authorization state is invalid: {workspace}")]
    InvalidLeaseSignature { workspace: String },

    #[error(
        "forced task operation requires the kimura recovery key on stdin.\nHint: {command} < \"{path}\""
    )]
    ForceRequiresRecoveryKey { command: String, path: PathBuf },

    #[error(
        "forced task operation received an invalid kimura recovery key on stdin.\nHint: {command} < \"{path}\""
    )]
    InvalidRecoveryKey { command: String, path: PathBuf },

    #[error("forced task operation could not fully revoke stranded authority for workspace {workspace}: {details}")]
    ForcedRecoveryCleanupIncomplete { workspace: String, details: String },

    #[error("workspace already has an active do: {workspace}")]
    ActiveLocalDo { workspace: String },

    #[error("workspace has no active local state: {workspace}")]
    NoActiveLocalState { workspace: String },

    #[error("workspace has no redoable undone do for task {task_id}")]
    NoRedoableUndoneDo { task_id: String },

    #[error("workspace has active local execution; close the current do/try before pausing: {workspace}")]
    PauseWhileLocalExecutionActive { workspace: String },

    #[error("workspace is already in active local execution; close the current do/try before using `kimura redo`: {workspace}")]
    RedoWhileLocalExecutionActive { workspace: String },

    #[error("workspace is in try mode; use `kimura do`, `kimura do --this`, or `kimura do --try <id>` instead of `kimura undo`: {workspace}")]
    UndoWhileTryActive { workspace: String },

    #[error("cannot switch away from task {task_id} in workspace {workspace} while local execution is active; close the current do/try first")]
    SwitchTaskWhileLocalExecutionActive { workspace: String, task_id: String },

    #[error("workspace has no active try set: {workspace}")]
    NoActiveTry { workspace: String },

    #[error("workspace is in try mode; use `kimura do`, `kimura do --this`, or `kimura do --try <id>` instead of `kimura done`: {workspace}")]
    DoneWhileTryActive { workspace: String },

    #[error("archived try not found: {try_id}")]
    ArchivedTryNotFound { try_id: String },

    #[error("archived try belongs to task {task_id}, but active task is {active_task_id}")]
    ArchivedTryWrongTask {
        try_id: String,
        task_id: String,
        active_task_id: String,
    },

    #[error("template not found: {template}")]
    TemplateNotFound { template: String },
}

#[derive(Debug, Error)]
pub enum CommandError {
    #[error("failed to run `{program}`: {source}")]
    Spawn {
        program: String,
        #[source]
        source: std::io::Error,
    },

    #[error("command failed: {program}{stderr}")]
    Failed { program: String, stderr: String },
}

#[derive(Debug, Error)]
pub enum KimuraError {
    #[error("could not find repo root containing kimura.toml")]
    RepoRootNotFound,

    #[error("repo already initialized for kimura at {path}")]
    RepoAlreadyInitialized { path: PathBuf },

    #[error("could not detect an existing jj or git repo from {path}\nHint: run `kimura init --vcs=jj` here to create a new jj repo first.")]
    InitRepoNotDetected { path: PathBuf },

    #[error(transparent)]
    TaskState(#[from] TaskStateError),

    #[error("I/O error while {context}: {source}")]
    Io {
        context: String,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to parse TOML file {path}: {source}")]
    TomlParse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },

    #[error("failed to serialize TOML for {context}: {source}")]
    TomlSerialize {
        context: String,
        #[source]
        source: toml::ser::Error,
    },

    #[error("failed to parse JSON file {path}: {source}")]
    JsonParse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    #[error("failed to serialize JSON for {context}: {source}")]
    JsonSerialize {
        context: String,
        #[source]
        source: serde_json::Error,
    },

    #[error(transparent)]
    Command(#[from] CommandError),

    #[error("invalid signing key: {0}")]
    InvalidSigningKey(String),

    #[error("invalid repo config shape: {0}")]
    ConfigShape(String),

    #[error("template already exists: {path}")]
    TemplateAlreadyExists { path: PathBuf },

    #[error("no editor configured; set VISUAL or EDITOR, or omit --open")]
    EditorNotConfigured,
}
