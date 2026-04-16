/**
@group WATCH.COMMAND
Watcher command-surface behavior.

@spec WATCH.COMMAND.START_REPORTS_RUNNING_REPO_WATCHER_STATUS
`kimura watch start` starts a repo-wide watcher and renders the running watcher status for that repo watcher.

@spec WATCH.COMMAND.STATUS_REPORTS_RUNNING_AND_STOPPED_REPO_WATCHER_STATES
`kimura watch status` renders the current repo-wide watcher state and exits nonzero when the repo watcher is not running.

@spec WATCH.COMMAND.STOP_STOPS_THE_RUNNING_REPO_WATCHER
`kimura watch stop` requests repo-wide watcher shutdown and renders the stopped repo watcher state after shutdown.

@spec WATCH.COMMAND.REPO_WATCHER_COVERS_TASK_WORKSPACES_STARTED_LATER
Once `kimura watch start` is running from the overworld, later `task start` or `task work` flows still fall under watcher coverage for their managed task workspaces.

@spec WATCH.COMMAND.REJECTS_EMPTY_WORKSPACE_OVERRIDE
Watcher command surfaces reject an explicit empty workspace override instead of creating empty-scope runtime state.
*/

/**
@spec WATCH.RESTORES_WORKSPACE_WRITES_WITHOUT_ACTIVE_LOCAL_EXECUTION
The watcher restores JJ-visible task-workspace writes when no active signed `do` or `try` authorization is present and records the restored paths.

@spec WATCH.ALLOWS_WORKSPACE_WRITES_WITH_ACTIVE_LOCAL_EXECUTION
The watcher allows JJ-visible task-workspace writes when the active signed `do` or `try` authorization matches the current task workspace.

@spec WATCH.DENIES_WORKSPACE_WRITES_ON_AUTHORIZATION_TASK_MISMATCH
The watcher restores JJ-visible task-workspace writes when the current workspace task does not match the active local execution authorization.

@spec WATCH.DENIES_TAMPERED_AUTHORIZATION_SIGNATURES
The watcher fails closed when the active local execution authorization signature is tampered.

@spec WATCH.IGNORES_JJ_IGNORED_PATHS
The watcher ignores files that JJ itself ignores instead of inventing a separate watch-scope model.

@spec WATCH.FAILS_CLOSED_AFTER_STATE_DIRECTORY_DELETION
The watcher keeps restoring JJ-visible task-workspace writes after the runtime state directory is deleted during an active watch session.
*/

/**
@spec WATCH.DIFFERENT_SESSIONS_CAN_HOLD_DIFFERENT_TASK_WORKSPACE_LEASES
Different ordinary sessions may hold active task-workspace leases for different task workspaces in the same repo without auto-pausing each other.
*/

/**
@spec WATCH.ONE_SESSION_CANNOT_HOLD_MULTIPLE_TASK_LEASES
Starting or resuming a different task rotates the ordinary session's active task-workspace lease instead of retaining multiple active task leases at once.
*/

/**
@spec WATCH.LEASED_WORKSPACES_ALLOW_ORDINARY_READS
Once a task workspace is actively leased, ordinary reads remain available in that workspace even when writes are rolled back outside an active `do` or `try`.
*/

/**
@spec WATCH.LEASED_WORKSPACES_PROTECT_WORKSPACE_LOCAL_CONTROL_SURFACES
Once a task workspace is actively leased, direct writes to workspace-local `.kimura` paths and workspace-local `.jj` paths outside `.jj/working_copy` fail with permission friction while ordinary writes inside `.jj/working_copy` remain available for JJ-visible task work.
*/

/**
@spec WATCH.LEASED_WORKSPACES_PROTECT_REPO_CONTROL_PLANE_FILES
While at least one task workspace is active, direct writes to kimura task files, workspace-state files, and the managed-workspace ignore entry fail with permission friction, while kimura-owned lifecycle commands can still update those surfaces.
*/

/**
@spec WATCH.PAUSE_REQUIRES_CURRENT_SESSION_CREDENTIAL
Pausing a task workspace requires the current task-workspace session credential rather than an unauthenticated repo-local state edit.
*/

/**
@spec WATCH.PAUSE_REJECTS_FOREIGN_SESSION_CREDENTIAL
Pausing a task workspace rejects a foreign session credential instead of accepting unauthenticated or mismatched authority.
*/

/**
@spec WATCH.SAME_SESSION_SWITCH_AUTO_PAUSES_PRIOR_LEASE
Starting or switching into a different task from the same ordinary session automatically pauses the prior idle task workspace when feasible instead of leaving both task workspaces live for that session.
*/

/**
@spec WATCH.MALFORMED_LAUNCHED_SESSION_BINDING_FAILS_CLOSED
Starting or resuming a different task fails closed when launched-session binding env is malformed instead of silently dropping back to an unbound start path.
*/

/**
@spec WATCH.SAME_SESSION_SWITCH_REJECTS_PRIOR_ACTIVE_LOCAL_EXECUTION
Starting or resuming a different task from the same ordinary session fails instead of auto-pausing when the prior task workspace still has an active `do` or `try` cycle open.
*/

/**
@spec WATCH.PAUSED_TASKS_ALLOW_FRESH_RESUME_BY_ANOTHER_AGENT
Paused task workspaces may be resumed by a different agent session, and resume mints a fresh task-workspace session credential instead of reusing the paused credential.
*/

/**
@spec WATCH.UNLEASED_WORKSPACES_DEFAULT_TO_PERMISSION_FRICTION
Unleased task workspaces default to unreadable or unwritable convenience friction when feasible so stray writes, grep, or glob discovery do not treat task-local contents as live repo state.
*/

/**
@spec WATCH.ROLLBACKS_ARE_WORKSPACE_ISOLATED
Unauthorized JJ-visible writes in one task workspace are restored only in that workspace and do not roll back same-relative-path changes in a different task workspace.
*/
