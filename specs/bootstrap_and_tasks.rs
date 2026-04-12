/**
@group LIFECYCLE.INIT
Repository bootstrap behavior.

@spec LIFECYCLE.INIT.EMPTY_REPO_REQUIRES_EXPLICIT_VCS
Repository bootstrap requires an explicit VCS mode in an empty directory with no existing jj or Git repo.

@spec LIFECYCLE.INIT.BOOTSTRAPS_NEW_JJ_REPO
Repository bootstrap creates a new colocated jj repo when the requested VCS mode is jj.

@spec LIFECYCLE.INIT.REUSES_EXISTING_JJ_REPO
Repository bootstrap reuses an existing jj repo instead of replacing it.

@spec LIFECYCLE.INIT.ADOPTS_EXISTING_GIT_REPO
Repository bootstrap adopts an existing Git repo into colocated jj state.
*/

/**
@group LIFECYCLE.TASK_CREATE
Task-creation behavior.

@spec LIFECYCLE.TASK_CREATE.INFERS_ACTIVE_PARENT_AND_INHERITS_CONTEXT
Task creation infers the active task as parent and inherits that parent's context by default.

@spec LIFECYCLE.TASK_CREATE.NO_PARENT_FORCES_ROOT_TASK
Task creation honors no-parent mode even when another task is active.

@spec LIFECYCLE.TASK_CREATE.EXPLICIT_PARENT_OVERRIDES_ACTIVE_TASK
Task creation honors an explicit parent selection instead of the current active task.

@spec LIFECYCLE.TASK_CREATE.DEFAULT_TEMPLATE_PRECEDES_EXPLICIT_TEMPLATE
Task creation applies the default template before overlaying an explicit template.
*/

/**
@group LIFECYCLE.TASK_START
Task-start behavior.

@spec LIFECYCLE.TASK_START.NON_HOME_WORKSPACE_CREATES_DEDICATED_TASK_HOME
Starting an unbound task from a non-home workspace creates a dedicated managed task home.

@spec LIFECYCLE.TASK_START.REUSES_EXISTING_TASK_HOME
Starting a task with an existing managed home reuses that home instead of rebinding the current workspace.
*/

/**
@spec LIFECYCLE.TASK_START.EMITS_EXECUTION_BRIEF_WITH_TASK_CONTEXT
Starting a task emits an execution brief with task description, planned work, context, acceptance contract, and current jj binding.
*/

/**
@spec LIFECYCLE.TASK_START.ACQUIRES_TASK_WORKSPACE_LEASE
Starting a task acquires task-workspace lease ownership for that task workspace before any `do` or `try` cycle begins.
*/

/**
@spec LIFECYCLE.TASK_START.REJECTS_PAUSED_TASKS_WITH_RESUME_GUIDANCE
Starting a paused task fails with guidance to use the explicit resume path instead of presenting pause as a clean fresh start.
*/

/**
@group LIFECYCLE.TASK_PAUSE
Task-pause behavior.
*/

/**
@spec LIFECYCLE.TASK_PAUSE.RELEASES_LEASE_AND_RETAINS_WORKSPACE
Pausing a task releases its active task-workspace lease while retaining the existing task workspace for later resume.
*/

/**
@spec LIFECYCLE.TASK_PAUSE.FORCE_WITH_RECOVERY_KEY_PAUSES_STRANDED_TASKS
Pausing a stranded failed-open task with `--force` and a valid recovery key on stdin force-closes local runtime state and leaves the task in the normal paused state.
*/

/**
@group LIFECYCLE.TASK_RESUME
Task-resume behavior.
*/

/**
@spec LIFECYCLE.TASK_RESUME.REQUIRES_EXPLICIT_RESUME_PATH
Resuming a paused task uses an explicit task-resume command path rather than overloading task start.
*/

/**
@spec LIFECYCLE.TASK_RESUME.REUSES_EXISTING_TASK_WORKSPACE
Resuming a paused task reuses its existing task workspace instead of creating a fresh workspace home.
*/

/**
@spec LIFECYCLE.TASK_RESUME.ACQUIRES_TASK_WORKSPACE_LEASE
Resuming a paused task reacquires task-workspace lease ownership for that task workspace before any `do` or `try` cycle begins.
*/

/**
@spec LIFECYCLE.TASK_RESUME.MINTS_FRESH_SESSION_CREDENTIAL
Resuming a paused task mints a fresh task-workspace session credential instead of reusing the paused credential.
*/

/**
@group LIFECYCLE.TASK_CLONE
Task-clone behavior.
*/

/**
@spec LIFECYCLE.TASK_CLONE.CREATES_DISTINCT_TASK_WITH_EXACT_CONTRACT_COPY
Cloning a task creates a distinct task id with the same immutable task contract as the source task.
*/

/**
@spec LIFECYCLE.TASK_CLONE.CREATES_FRESH_TASK_WORKSPACE_FROM_SOURCE_CHANGE
Cloning a task creates a fresh task workspace seeded from the source task's current jj change instead of reusing the source workspace.
*/

/**
@spec LIFECYCLE.TASK_CLONE.RECORDS_DISTRIBUTED_PROVENANCE_ON_TASKS
Cloning a task records distributed provenance on the source and cloned task files instead of relying on centralized lineage state.
*/

/**
@group LIFECYCLE.TASK_VIEW
Task visibility behavior across status and show surfaces.

@spec LIFECYCLE.TASK_VIEW.NO_ACTIVE_TASK_MESSAGE
Task status renders a clean no-active-task message for a workspace with no active task.

@spec LIFECYCLE.TASK_VIEW.PAUSED_TASK_MESSAGE
Task status renders the paused task instead of a no-active-task message when the current workspace is paused on a task.

@spec LIFECYCLE.TASK_VIEW.LIVE_SUBTASKS_AND_ACCEPTANCE_SUMMARY
Task views surface live subtasks together with the acceptance-contract summary.

@spec LIFECYCLE.TASK_VIEW.ROLLED_UP_DESCENDANTS_RENDER_SEPARATELY
Task views render rolled-up descendants separately from live subtasks.
*/

/**
@group LIFECYCLE.TASK_CANCEL
Task-cancel behavior.

@spec LIFECYCLE.TASK_CANCEL.DELETES_DRAFT_TASKS
Canceling a draft task with no history deletes it instead of archiving it.

@spec LIFECYCLE.TASK_CANCEL.ARCHIVES_HISTORY_BEARING_TASKS_AND_CLEARS_RUNTIME
Canceling a history-bearing task archives it and clears its runtime bindings.

@spec LIFECYCLE.TASK_CANCEL.NO_ARCHIVE_FORCES_DELETE
Canceling with the no-archive override deletes task state even when the task has history.

@spec LIFECYCLE.TASK_CANCEL.CASCADES_TO_DESCENDANTS
Canceling a task cascades through descendant tasks.

@spec LIFECYCLE.TASK_CANCEL.ARCHIVES_PARENT_WHEN_DESCENDANT_HAS_HISTORY
Canceling a parent archives the parent when any descendant has execution history.

@spec LIFECYCLE.TASK_CANCEL.ARCHIVES_CLONE_SOURCE_TASKS
Canceling a task that has been cloned archives it instead of deleting it even when it has no local execution history.

@spec LIFECYCLE.TASK_CANCEL.NO_ARCHIVE_REQUIRES_FORCE_TO_BREAK_CLONE_PROVENANCE
Canceling a clone-source task with `--no-archive` requires an explicit force override before deleting provenance-bearing task state.

@spec LIFECYCLE.TASK_CANCEL.FORCE_WITH_RECOVERY_KEY_CLEANS_STRANDED_RUNTIME_BEFORE_CANCEL
Canceling a stranded failed-open task with `--force` and a valid recovery key on stdin force-closes stranded runtime state before applying ordinary cancel semantics.
*/
