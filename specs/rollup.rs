/**
@group LIFECYCLE.ROLLUP
Task rollup behavior.

@spec LIFECYCLE.ROLLUP.REJECTS_OPEN_TASKS
Rollup rejects source tasks that are not accepted yet.

@spec LIFECYCLE.ROLLUP.REJECTS_ACCEPTED_PARENT_WITH_UNROLLED_DESCENDANTS
Rollup rejects an accepted parent while it still has live descendant tasks that must be rolled up first.

@spec LIFECYCLE.ROLLUP.FOLDS_ACCEPTED_SIBLINGS_INTO_PARENT
Rollup folds accepted sibling tasks into their open parent, archives the sources, and records provenance.

@spec LIFECYCLE.ROLLUP.ARCHIVES_TOP_LEVEL_TASKS_ONTO_CONFIGURED_BASE
Rollup can archive accepted top-level tasks onto the configured rollup base revision.

@spec LIFECYCLE.ROLLUP.CLEANS_UP_EPHEMERAL_BASE_WORKSPACE
Rolling up accepted top-level tasks onto a configured base revision forgets and removes the temporary rollup workspace after recording the rollup result.

@spec LIFECYCLE.ROLLUP.REMOVES_ARCHIVED_SOURCE_TASK_WORKSPACES
Rolling up accepted source tasks removes their dedicated managed task workspaces instead of leaving closed task homes behind after archive.

@spec LIFECYCLE.ROLLUP.SHELL_HANDOFF_ENTERS_PARENT_TASK_WORKSPACE
Interactive rollup into an open parent task hands the shell or TUI session into the parent task workspace with fresh ordinary session authority instead of leaving the operator in the rolled-up child workspace.

@spec LIFECYCLE.ROLLUP.SHELL_HANDOFF_RETURNS_TO_BASE_WORKSPACE
Interactive rollup of top-level tasks onto the configured base returns the shell or TUI session to the base or default workspace and clears task-workspace session authority.
*/

/**
@spec LIFECYCLE.ROLLUP.REJECTS_MULTIPLE_TASKS_FROM_THE_SAME_FORK_LINEAGE
Rollup rejects selecting multiple tasks from the same fork lineage by default.
*/

/**
@spec LIFECYCLE.ROLLUP.HAS_NO_VCS_REMOTE_SIDE_EFFECTS
Rollup does not publish, push, fetch, or update remote-tracking VCS state.
*/

/**
@spec LIFECYCLE.ROLLUP.PRESERVES_SOURCE_TASK_IDENTITY
Rollup preserves the contributing source task identities instead of collapsing them into one synthetic replacement task.
*/
