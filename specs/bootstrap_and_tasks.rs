/**
@group LIFECYCLE.CLI
Top-level CLI behavior.

@spec LIFECYCLE.CLI.TOP_LEVEL_HELP_RENDERS_COMMAND_USAGE
Top-level `kimura --help` renders command usage for the binary and lists the available top-level commands.
*/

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

@spec LIFECYCLE.INIT.BOOTSTRAPS_ONLY_KIMURA_REPO_SURFACES
Repository bootstrap writes only `kimura` repo state and does not scaffold Codex plugin or hook-installation surfaces.

@spec LIFECYCLE.INIT.REJECTS_NON_FILE_BOOTSTRAP_CONFLICTS
Repository bootstrap fails instead of silently treating a conflicting non-file path as an already-written bootstrap file.

@group LIFECYCLE.REPO_CONFIG
Repo-config path behavior.

@spec LIFECYCLE.REPO_CONFIG.CANONICAL_PATH_IS_KIMURA_TOML
Canonical repo-local kimura config lives at `kimura.toml` in the repo root.
*/

/**
@group LIFECYCLE.TASK_CREATE
Task-creation behavior.

@spec LIFECYCLE.TASK_CREATE.INFERS_ACTIVE_PARENT_AND_INHERITS_CONTEXT
Task creation infers the active task as parent and inherits that parent's context by default.

@spec LIFECYCLE.TASK_CREATE.ROOT_MODE_FORCES_TOP_LEVEL_TASK
Task creation honors root mode even when another task is active.

@spec LIFECYCLE.TASK_CREATE.EXPLICIT_PARENT_OVERRIDES_ACTIVE_TASK
Task creation honors an explicit parent selection instead of the current active task.

@spec LIFECYCLE.TASK_CREATE.DEFAULT_TEMPLATE_PRECEDES_EXPLICIT_TEMPLATE
Task creation applies the default template before overlaying an explicit template.
*/

/**
@group LIFECYCLE.TASK_CONTRACT
Task-contract mutability and freeze behavior.

@spec LIFECYCLE.TASK_CONTRACT.UNSTARTED_TASKS_ALLOW_CONTRACT_EDITS
Unstarted tasks allow contract edits during setup instead of freezing all task contract fields immediately at creation time.

@spec LIFECYCLE.TASK_CONTRACT.FIRST_START_FREEZES_TASK_CONTRACT
The first task start freezes the task contract so later direct mutation is rejected.

@spec LIFECYCLE.TASK_CONTRACT.FROZEN_TASKS_PERSIST_RUNTIME_STATE_IN_RUNTIME_SIDECAR
Frozen tasks persist mutable workflow state in the repo-local `.kimura/runtime/tasks/<task-id>.toml` sidecar instead of rewriting the frozen task contract file.

@spec LIFECYCLE.TASK_CONTRACT.FROZEN_TASK_FILES_NORMALIZE_TO_CONTRACT_ONLY_SNAPSHOTS
Frozen task files normalize down to contract-only snapshots on disk instead of retaining stale runtime fields after runtime state moves to the sidecar.

@spec LIFECYCLE.TASK_CONTRACT.TEMPLATE_DERIVED_WORK_AND_REVIEW_CONFIG_REMAIN_EDITABLE_UNTIL_START
Template-derived task `work` and `review` configuration remain editable until the task is first started.
*/

/**
@group LIFECYCLE.TASK_START
Task-start behavior.

@spec LIFECYCLE.TASK_START.NON_HOME_WORKSPACE_CREATES_DEDICATED_TASK_HOME
Starting an unbound task from an unbound JJ workspace creates a dedicated managed task home instead of rebinding that JJ workspace itself.

@spec LIFECYCLE.TASK_START.CHILD_TASK_HOME_STARTS_FROM_PARENT_CHANGE
Starting a child task whose parent already has a bound task workspace seeds its dedicated task workspace from the parent task's current jj change instead of from the default or base workspace.

@spec LIFECYCLE.TASK_START.PARALLEL_CHILD_STARTS_YIELD_USABLE_CHILD_WORKSPACES
Starting sibling child tasks under an unstarted parent yields usable child workspaces seeded from the current repo contents instead of empty or broken task homes.

@spec LIFECYCLE.TASK_START.REUSES_EXISTING_TASK_HOME
Starting a task with an existing managed home reuses that home instead of rebinding the current workspace.
*/

/**
@spec LIFECYCLE.TASK_START.EMITS_EXECUTION_BRIEF_WITH_TASK_CONTEXT
Starting a task emits an execution brief with task description, planned work, context, acceptance contract, and current jj binding.

@spec LIFECYCLE.TASK_START.DOES_NOT_ENTER_WORK_SURFACE
Task start establishes task workspace state without launching the configured work surface.
*/

/**
@spec LIFECYCLE.TASK_START.ACQUIRES_TASK_WORKSPACE_LEASE
Starting a task acquires ordinary session authority for that task workspace before any `do` or `try` cycle begins.

@spec LIFECYCLE.TASK_START.FAILED_SESSION_SETUP_DOES_NOT_PUBLISH_ACTIVE_STATE
If task start fails before session authority is fully established, it does not leave the target task workspace published as active.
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
Pausing a task releases ordinary session authority for that task workspace while retaining the existing task workspace for later resume.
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
Resuming a paused task reacquires ordinary session authority for that task workspace before any `do` or `try` cycle begins.

@spec LIFECYCLE.TASK_RESUME.FAILED_SESSION_SETUP_PRESERVES_PAUSED_STATE
If task resume fails before session authority is fully established, it preserves the task workspace's paused state instead of publishing it as active.
*/

/**
@spec LIFECYCLE.TASK_RESUME.MINTS_FRESH_SESSION_CREDENTIAL
Resuming a paused task mints a fresh task-workspace session credential instead of reusing the paused credential.
*/

/**
@spec LIFECYCLE.TASK_RESUME.EMITS_EXECUTION_BRIEF_WITH_TASK_CONTEXT
Resuming a task emits the same full execution brief as task start, including task description, planned work, context, acceptance contract, and current jj binding.

@spec LIFECYCLE.TASK_RESUME.DOES_NOT_ENTER_WORK_SURFACE
Task resume reestablishes task workspace state without launching the configured work surface.
*/

/**
@group LIFECYCLE.TASK_FORK
Task-fork behavior.
*/

/**
@spec LIFECYCLE.TASK_FORK.CREATES_DISTINCT_TASK_IDENTITY
Forking a task creates a distinct task id instead of reusing the source task identity.
*/

/**
@spec LIFECYCLE.TASK_FORK.CREATES_FRESH_TASK_WORKSPACE_FROM_CURRENT_SOURCE_STATE
Forking a task creates a fresh task workspace seeded from the source task's current workspace state, including dirty contents, instead of reusing the source workspace.
*/

/**
@spec LIFECYCLE.TASK_FORK.RECORDS_DISTRIBUTED_PROVENANCE_ON_TASKS
Forking a task records distributed provenance on the source and forked task files instead of relying on centralized lineage state.
*/

/**
@group LIFECYCLE.TASK_VIEW
Task visibility behavior across status and show surfaces.

@spec LIFECYCLE.TASK_VIEW.NO_ACTIVE_TASK_MESSAGE
Task status renders a clean no-active-task message when the current JJ workspace has no active or paused bound task.

@spec LIFECYCLE.TASK_VIEW.PAUSED_TASK_MESSAGE
Task status renders the paused task instead of a no-active-task message when status is explicitly scoped to a paused task workspace.

@spec LIFECYCLE.TASK_VIEW.TOP_LEVEL_STATUS_ALIASES_ACTIVE_TASK_STATUS
Top-level `kimura status` reuses the same current-workspace status surface as `kimura task status` instead of introducing a second status model.

@spec LIFECYCLE.TASK_VIEW.STATUS_SURFACES_CURRENT_EXECUTION_NODE
Task status surfaces the current active do or try node for the active task when local execution is open.

@spec LIFECYCLE.TASK_VIEW.STATUS_LISTS_MAINLINE_DO_HISTORY
Task status lists the task's mainline do checkpoints as a flat history with task-scoped do ids.

@spec LIFECYCLE.TASK_VIEW.STATUS_LISTS_ARCHIVED_TRIES_WITH_PARENT_POINTERS
Task status lists archived tries as a flat history with each try's explicit parent-node pointer.

@spec LIFECYCLE.TASK_VIEW.STATUS_SURFACES_REDOABLE_UNDONE_DO
Task status surfaces the one redoable undone do when it exists.

@spec LIFECYCLE.TASK_VIEW.STATUS_READS_LOCAL_RUNTIME_STATE_WITHOUT_CREATING_IT
Task status reads user-local local-execution runtime state without creating the XDG `kimura` local-runtime directory when no local runtime state exists yet.

@spec LIFECYCLE.TASK_VIEW.LIVE_SUBTASKS_AND_ACCEPTANCE_SUMMARY
Task views surface live subtasks together with the acceptance-contract summary.

@spec LIFECYCLE.TASK_VIEW.ROLLED_UP_DESCENDANTS_RENDER_SEPARATELY
Task views render rolled-up descendants separately from live subtasks.
*/

/**
@group LIFECYCLE.TASK_STATUS
Open-task progress status behavior.

@spec LIFECYCLE.TASK_STATUS.STARTED_TASKS_RENDER_ACTIVE
Once a task has been started and bound to its own JJ workspace, task status surfaces it as active rather than still planned.

@spec LIFECYCLE.TASK_STATUS.DESCENDANT_PROGRESS_PROMOTES_THE_PARENT
A parent task with live or rolled-up descendant work renders as active rather than still planned.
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

@spec LIFECYCLE.TASK_CANCEL.ARCHIVES_FORK_SOURCE_TASKS
Canceling a task that has been forked archives it instead of deleting it even when it has no local execution history.

@spec LIFECYCLE.TASK_CANCEL.NO_ARCHIVE_REQUIRES_FORCE_TO_BREAK_FORK_PROVENANCE
Canceling a fork-source task with `--no-archive` requires an explicit force override before deleting provenance-bearing task state.

@spec LIFECYCLE.TASK_CANCEL.FORCE_WITH_RECOVERY_KEY_CLEANS_STRANDED_RUNTIME_BEFORE_CANCEL
Canceling a stranded failed-open task with `--force` and a valid recovery key on stdin force-closes stranded runtime state before applying ordinary cancel semantics.

@spec LIFECYCLE.TASK_CANCEL.REMOVES_MANAGED_TASK_WORKSPACE_HOME
Canceling a task removes its dedicated managed task workspace from jj and from disk instead of leaving dead task workspaces behind.

*/
