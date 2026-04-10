use std::path::PathBuf;

use thiserror::Error;

pub type Result<T> = std::result::Result<T, TjjError>;

#[derive(Debug, Error)]
pub enum UsageError {
    #[error("init does not accept positional arguments")]
    InitDoesNotAcceptPositionalArguments,

    #[error("task create requires a title")]
    TaskCreateRequiresTitle,

    #[error("{command} requires a template name")]
    TemplateRequiresName { command: &'static str },

    #[error("{flag} requires a value")]
    MissingFlagValue { flag: &'static str },

    #[error("{command} does not accept arguments")]
    UnexpectedArguments { command: &'static str },

    #[error("{command} requires exactly one task id")]
    RequiresOneTaskId { command: &'static str },

    #[error("task audit requires <task-id> <acceptance-id>")]
    TaskAuditRequiresIds,

    #[error("unrecognized create flag: {flag}")]
    InvalidCreateFlag { flag: String },

    #[error("unrecognized close flag: {flag}")]
    InvalidCloseFlag { flag: String },

    #[error("unrecognized cancel flag: {flag}")]
    InvalidCancelFlag { flag: String },

    #[error("unrecognized template flag: {flag}")]
    InvalidTemplateFlag { flag: String },

    #[error("unrecognized watch flag: {flag}")]
    InvalidWatchFlag { flag: String },

    #[error("unrecognized audit flag: {flag}")]
    InvalidAuditFlag { flag: String },

    #[error("task audit requires --summary")]
    TaskAuditRequiresSummary,

    #[error("invalid verdict: {value}")]
    InvalidVerdict { value: String },

    #[error("unrecognized init flag: {flag}")]
    InvalidInitFlag { flag: String },

    #[error("invalid init profile: {value}")]
    InvalidInitProfile { value: String },

    #[error("invalid init vcs mode: {value}")]
    InvalidInitVcs { value: String },

    #[error("watch run requires --workspace <name>")]
    WatchRunRequiresWorkspace,

    #[error("{command} requires at least one matcher")]
    WatchRequiresMatcher { command: &'static str },

    #[error("do requires a description")]
    DoRequiresDescription,

    #[error("try requires a description")]
    TryRequiresDescription,

    #[error("unrecognized do flag: {flag}")]
    InvalidDoFlag { flag: String },
}

#[derive(Debug, Error)]
pub enum TaskStateError {
    #[error("task file not found for id: {task_id}")]
    NotFound { task_id: String },

    #[error("multiple task files found for id: {task_id}")]
    DuplicateId { task_id: String },

    #[error("workspace task id set but task file missing: {task_id}")]
    WorkspaceTaskFileMissing { task_id: String },

    #[error("acceptance item not found: {acceptance_id}")]
    AcceptanceNotFound { acceptance_id: String },

    #[error("acceptance item is not audited: {acceptance_id}")]
    AcceptanceNotAudited { acceptance_id: String },

    #[error("workspace has no active task: {workspace}")]
    WorkspaceHasNoActiveTask { workspace: String },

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
