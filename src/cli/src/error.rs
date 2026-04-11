use std::path::PathBuf;

use thiserror::Error;

pub type Result<T> = std::result::Result<T, TjjError>;

#[derive(Debug, Error)]
pub enum UsageError {
    #[error("{command} requires at least one matcher")]
    WatchRequiresMatcher { command: &'static str },
}

#[derive(Debug, Error)]
pub enum TaskStateError {
    #[error("task file not found for id: {task_id}")]
    NotFound { task_id: String },

    #[error("multiple task files found for id: {task_id}")]
    DuplicateId { task_id: String },

    #[error("workspace task id set but task file missing: {task_id}")]
    WorkspaceTaskFileMissing { task_id: String },

    #[error("review item not found: {review_id}")]
    ReviewNotFound { review_id: String },

    #[error("item is not a review: {review_id}")]
    ItemNotReview { review_id: String },

    #[error("duplicate rollup task id: {task_id}")]
    DuplicateRollupTask { task_id: String },

    #[error("task {task_id} is not accepted and cannot be rolled up (status: {status})")]
    TaskNotAcceptedForRollup { task_id: String, status: String },

    #[error("task {task_id} has no recorded jj change to roll up")]
    TaskMissingJjChange { task_id: String },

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

    #[error("cannot roll accepted descendants into already-accepted parent task {parent_task_id}")]
    RollupIntoAcceptedParent { parent_task_id: String },

    #[error("task contract mutated after creation: {task_id}")]
    TaskContractMutated { task_id: String },

    #[error("task {task_id} has live descendant tasks that must be rolled up first: {descendant_ids}")]
    LiveDescendants {
        task_id: String,
        descendant_ids: String,
    },

    #[error("workspace has no active task: {workspace}")]
    WorkspaceHasNoActiveTask { workspace: String },

    #[error("task {task_id} is accepted and cannot accept new local execution")]
    TaskAcceptedForExecution { task_id: String },

    #[error("workspace already has an active do lease: {workspace}")]
    LeaseAlreadyActive { workspace: String },

    #[error("workspace has no active do lease: {workspace}")]
    NoActiveLease { workspace: String },

    #[error("workspace already has an active do: {workspace}")]
    ActiveLocalDo { workspace: String },

    #[error("workspace has no active local state: {workspace}")]
    NoActiveLocalState { workspace: String },

    #[error("workspace has no active try set: {workspace}")]
    NoActiveTry { workspace: String },

    #[error("workspace is in try mode; use `tjj do`, `tjj do --this`, or `tjj do --try <id>` instead of `tjj done`: {workspace}")]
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
pub enum TjjError {
    #[error(transparent)]
    Usage(#[from] UsageError),

    #[error("could not find repo root containing .tjj.toml")]
    RepoRootNotFound,

    #[error("repo already initialized for tjj at {path}")]
    RepoAlreadyInitialized { path: PathBuf },

    #[error("could not detect an existing jj or git repo from {path}\nHint: run `tjj init --vcs=jj` here to create a new jj repo first.")]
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
