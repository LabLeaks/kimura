/**
@spec WATCH.RESTORES_UNAUTHORIZED_PROTECTED_CHANGES
The watcher restores unauthorized writes to protected paths and records the restored paths.

@spec WATCH.ALLOWS_PROTECTED_CHANGES_WITH_MATCHING_TASK_LEASE
The watcher allows protected writes when the active authorization matches the leased task.

@spec WATCH.DENIES_PROTECTED_CHANGES_ON_LEASE_MISMATCH
The watcher restores protected writes when the leased active task does not match the authorization.

@spec WATCH.DENIES_TAMPERED_AUTHORIZATION_SIGNATURES
The watcher fails closed when the task workspace authorization signature is tampered.

@spec WATCH.APPLIES_SESSION_ADDITIONS_AND_IGNORES
The watcher applies per-session scope additions and ignores on top of the stored watch scope.

@spec WATCH.SCOPE_COMMANDS_RENDER_EXPLICIT_SCOPE
Watch scope commands render the explicit protected scope after updates and listing.

@spec WATCH.FAILS_CLOSED_AFTER_STATE_DIRECTORY_DELETION
The watcher keeps restoring protected paths after the runtime state directory is deleted during an active watch session.
*/

/**
@spec WATCH.SINGLE_ACTIVE_LEASE_HOLDER
Exactly one session holds the active lease for a task workspace at a time.

@planned
*/

/**
@spec WATCH.ONE_SESSION_CANNOT_HOLD_MULTIPLE_TASK_LEASES
One ordinary task-workspace session cannot hold active leases for multiple tasks at the same time.

@planned
*/

/**
@spec WATCH.LEASED_WORKSPACES_ALLOW_ORDINARY_READ_WRITE
Once a task workspace is actively leased for execution, ordinary reads and writes are allowed in that workspace while signed lifecycle transitions still gate protected task state.

@planned
*/

/**
@spec WATCH.PAUSE_REQUIRES_CURRENT_SESSION_CREDENTIAL
Pausing a task workspace requires the current task-workspace session credential rather than an unauthenticated repo-local state edit.
*/

/**
@spec WATCH.LEASE_GIVEUP_REQUIRES_SIGNED_TRANSITION
Giving up or pausing a task-workspace lease requires the current session authority rather than an unauthenticated repo-local state edit.
*/

/**
@spec WATCH.SWITCHING_TASK_AUTO_PAUSES_PRIOR_LEASE
Starting or switching into a different task automatically pauses the prior leased task workspace when feasible instead of leaving both task workspaces live.
*/

/**
@spec WATCH.SWITCHING_TASK_REJECTS_PRIOR_ACTIVE_LOCAL_EXECUTION
Starting or resuming a different task fails instead of auto-pausing when the prior leased task workspace still has an active `do` or `try` cycle open.
*/

/**
@spec WATCH.PAUSED_TASKS_ALLOW_FRESH_RESUME_BY_ANOTHER_AGENT
Paused task workspaces may be resumed by a different agent session, and resume mints a fresh task-workspace session credential instead of reusing the paused credential.
*/

/**
@spec WATCH.UNLEASED_WORKSPACES_DEFAULT_TO_PERMISSION_FRICTION
Unleased task workspaces default to unreadable or unwritable convenience friction when feasible so stray writes, grep, or glob discovery do not treat task-local contents as live repo state.
*/
