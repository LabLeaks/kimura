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
*/

/**
@spec LIFECYCLE.ROLLUP.FORK_LINEAGE_PREFERS_SINGLE_BRANCH
Rollup normally chooses one canonical fork-lineage branch instead of co-rolling sibling forks by default.

@planned
*/

/**
@spec LIFECYCLE.ROLLUP.HAS_NO_REMOTE_SIDE_EFFECTS
Rollup has no publish, push, fetch, or other remote side effects.

@planned
*/

/**
@spec LIFECYCLE.ROLLUP.PRESERVES_SOURCE_TASK_IDENTITY
Rollup preserves the contributing source task identities instead of collapsing them into one synthetic replacement task.

@planned
*/

/**
@spec LIFECYCLE.ROLLUP.REQUIRES_CANONICAL_SELECTION_ACROSS_TASK_COPIES
Rollup across copied task lineages requires selecting a canonical solution path rather than implicitly treating parallel copies as one combined completion.
*/
