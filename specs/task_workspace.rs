/**
@group TASK_WORKSPACE.PATH
Task-workspace path model.
*/

/**
@spec TASK_WORKSPACE.PATH.STARTS_IN_EXPLICIT_TASK_WORKSPACE
Starting a task launches the session into an explicit task-workspace path for that task.

@planned
*/

/**
@spec TASK_WORKSPACE.PATH.HUMANS_AND_AGENTS_SHARE_TASK_WORKSPACE_SHAPE
Human shells, agent tool calls, and subagents use the same task-workspace path shape for the active task.

@planned
*/

/**
@group TASK_WORKSPACE.CREDENTIALS
Task-workspace session credential model.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.IMPLICIT_SESSION_AUTHORITY
Task start establishes task-workspace lifecycle authority implicitly for the launched session instead of requiring manual token entry on `do`, `try`, or `done`.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.LIVE_AUTHORITY_LIVES_IN_USER_LOCAL_XDG_STATE
Authority-bearing task-workspace keys, session credentials, and revocation state live in the user-local XDG `kimura` state root rather than repo-local state.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.DISTINCT_FROM_REVIEW_SIGNOFF_SECRET
Task-workspace session credentials remain separate trust objects from privileged review-signing secrets.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.BIND_TO_TASK_WORKSPACE_SCOPE
Task-workspace session credentials bind to one repo, task, and task-workspace path rather than floating across tasks or repos.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.STATE_TRANSITIONS_REQUIRE_SIGNED_AUTHORITY
Leasing, pausing, resuming, and closing task-local lifecycle state transitions require valid task-workspace session authority even though open task-workspace contents may remain editable.

@planned
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.AUTO_RESOLVE_FROM_USER_LOCAL_STATE
Ordinary task-local lifecycle commands resolve the current task-workspace session authority from user-local `kimura` state when explicit credential routing is not provided.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.PAUSE_OR_RESUME_ROTATES_SESSION_AUTHORITY
Pausing or resuming a task workspace revokes prior ordinary session credentials for that task workspace and rotates to fresh authority on resume.
*/

/**
@group TASK_WORKSPACE.RECOVERY
Task-workspace recovery and lineage model.
*/

/**
@spec TASK_WORKSPACE.RECOVERY.COPY_LINEAGE_PRESERVES_IMMUTABLE_CONTRACT
Exact task copy-lineage preserves the immutable task contract while creating a distinct task identity.
*/

/**
@spec TASK_WORKSPACE.RECOVERY.LOST_AUTHORITY_REQUIRES_EXACT_COPY_LINEAGE
Losing task-workspace authority does not reclaim the original task; recovery proceeds by exact copy-lineage into fresh authority without mutating or reopening the original task.

@planned
*/

/**
@spec TASK_WORKSPACE.RECOVERY.COPY_LINEAGE_SUPPORTS_PARALLEL_SOLUTIONING
Exact task copy-lineage is the same first-class primitive for lost-authority recovery, fresh-workspace handoff, and parallel solutioning.

@planned
*/

/**
@spec TASK_WORKSPACE.RECOVERY.CLONE_PROVENANCE_LIVES_ON_TASKS
Task clone provenance lives on the task files themselves so clone ancestry can be reconstructed from live and archived tasks without a centralized lineage registry.
*/

/**
@spec TASK_WORKSPACE.RECOVERY.METADATA_CHANGES_USE_NEW_TASK_DERIVATION
Changing task metadata uses a new-task derivation path rather than a copy-lineage fork of the same task.

@planned
*/

/**
@group TASK_WORKSPACE.REPAIR
Human-only exceptional repair authority for stranded task-workspace state.
*/

/**
@spec TASK_WORKSPACE.REPAIR.HUMAN_ONLY_REPAIR_AUTHORITY_LIVES_IN_USER_LOCAL_XDG_STATE
Human-only repair authority for stranded task-workspace state lives in the user-local XDG `kimura` state root rather than repo-local state.
*/

/**
@spec TASK_WORKSPACE.REPAIR.FORCE_OPERATIONS_READ_RECOVERY_KEY_FROM_STDIN
Recovery-authorized forced task operations read the human-only recovery key from stdin rather than from ordinary task-session routing.
*/

/**
@spec TASK_WORKSPACE.REPAIR.MISSING_STDIN_KEY_GUIDES_TO_RESOLVED_XDG_KEY_PATH
Forced task operations without a valid recovery key on stdin fail with guidance that includes the exact resolved XDG recovery-key path and shell-redirection syntax.
*/

/**
@spec TASK_WORKSPACE.REPAIR.FORCE_REVOKES_STRANDED_TASK_WORKSPACE_AUTHORITY
Human-only repair authority can force-revoke stranded task-workspace lease and session authority when the ordinary session key is lost.
*/

/**
@spec TASK_WORKSPACE.REPAIR.CANNOT_AUTHORIZE_ORDINARY_LOCAL_EXECUTION
Human-only repair authority cannot stand in for ordinary `do`, `try`, `done`, or review-signoff execution authority.

@planned
*/

/**
@spec TASK_WORKSPACE.REPAIR.CANNOT_MUTATE_IMMUTABLE_TASK_CONTRACT
Human-only repair authority cannot mutate immutable task metadata or acceptance contract.

@planned
*/

/**
@spec TASK_WORKSPACE.REPAIR.FORCE_CLOSE_DOES_NOT_SYNTHESIZE_ORDINARY_PROGRESS
Recovery-authorized forced task operations do not synthesize `done`, acceptance progress, review progress, or ordinary local execution history while closing stranded runtime state.
*/

/**
@group TASK_WORKSPACE.HARNESS
Harness and policy boundary for task workspaces.
*/

/**
@spec TASK_WORKSPACE.HARNESS.NATIVE_POLICY_OWNS_KIMURA_STATE_BOUNDARY
Native harness or plugin policy, not `kimura` core, owns ordinary agent access policy for `.kimura/` instead of `kimura` implementing a second sandbox layer.

@planned
*/
