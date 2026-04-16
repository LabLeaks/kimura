/**
@group LIFECYCLE.ROLLUP
Task rollup behavior.

@spec LIFECYCLE.ROLLUP.REJECTS_OPEN_TASKS
Rollup rejects source tasks that are not accepted yet.

@spec LIFECYCLE.ROLLUP.REJECTS_ACCEPTED_PARENT_WITH_UNROLLED_DESCENDANTS
Rollup rejects an accepted parent while it still has live descendant tasks that must be rolled up first.

@spec LIFECYCLE.ROLLUP.FOLDS_ACCEPTED_SIBLINGS_INTO_PARENT
Rollup folds accepted sibling tasks into their open parent, archives the sources, and records provenance.

@spec LIFECYCLE.ROLLUP.FOLDS_COMPLETED_CHILD_WORK_INTO_PARENT
Rollup folds the completed accepted child work into the parent instead of losing it when each child advances to a fresh follow-on baseline after `done`.

@spec LIFECYCLE.ROLLUP.ARCHIVES_TOP_LEVEL_TASKS_ONTO_CONFIGURED_BASE
Rollup can archive accepted top-level tasks onto the configured rollup base revision.

@spec LIFECYCLE.ROLLUP.CLEANS_UP_EPHEMERAL_BASE_WORKSPACE
Rolling up accepted top-level tasks onto a configured base revision forgets and removes the temporary rollup workspace after recording the rollup result.

@spec LIFECYCLE.ROLLUP.REMOVES_ARCHIVED_SOURCE_TASK_WORKSPACES
Rolling up accepted source tasks removes their dedicated managed task workspaces instead of leaving closed task homes behind after archive.

@spec LIFECYCLE.ROLLUP.ARCHIVES_ACCEPTED_CHILDREN_WHILE_PARENT_REMAINS_ACTIVE
Rollup can archive accepted child tasks while their parent remains active instead of failing during closeout because the parent still holds task-home authority.

@spec LIFECYCLE.ROLLUP.LEAVES_PARENT_WORKSPACE_AT_THE_MERGED_RESULT
Rollup leaves the parent workspace at the merged result instead of reverting the merged files after the child tasks are folded in.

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
