/**
@group TASK_WORKSPACE.PATH
Task-workspace path model.
*/

/**
@spec TASK_WORKSPACE.PATH.MANAGED_TASK_WORKSPACES_LIVE_IN_REPO_LOCAL_ROOT
Dedicated managed task workspaces live under a repo-local `.kimura-workspaces/` root instead of a sibling directory outside the repo tree.
*/

/**
@spec TASK_WORKSPACE.PATH.MANAGED_WORKSPACE_PATH_FOLLOWS_TASK_WORKSPACE_NAME
When a task binds to an explicit managed task-workspace name, the managed workspace directory path follows that workspace name instead of silently falling back to the task id.

@spec TASK_WORKSPACE.PATH.PAUSED_PARENT_WORKSPACE_FRICTION_IS_RESTORED_ON_CHILD_HOME_FAILURE
If child task-workspace creation temporarily unlocks a paused parent workspace and workspace creation then fails, the paused parent's permission friction is restored before the error returns.
*/

/**
@spec TASK_WORKSPACE.PATH.HUMANS_AND_TOOLS_SHARE_TASK_WORKSPACE_ROOT
Interactive human tools and launched agent tools can use the same task-workspace root shape for the active task workspace.
*/

/**
@group TASK_WORKSPACE.CREDENTIALS
Task-workspace session credential model.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.IMPLICIT_SESSION_AUTHORITY
`kimura task work` establishes task-workspace lifecycle authority implicitly for the launched work session instead of requiring manual token entry on `do`, `try`, or `done`.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.ACTIVE_AUTHORITY_STATE_LIVES_IN_USER_LOCAL_XDG_STATE
Active task-workspace session credentials and lease authority state live in the user-local XDG `kimura` state root rather than repo-local state.

@spec TASK_WORKSPACE.CREDENTIALS.LOCAL_EXECUTION_RUNTIME_STATE_LIVES_IN_USER_LOCAL_XDG_STATE
Ordinary `do` and `try` runtime state and execution-authorization state live in the user-local XDG `kimura` state root rather than repo-local state.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.DISTINCT_FROM_TASK_APPROVAL_SECRET
Task-workspace session credentials remain separate trust objects from privileged task-approval secrets.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.BIND_TO_TASK_WORKSPACE_SCOPE
Task-workspace session credentials bind to one repo, task, and task-workspace path rather than floating across tasks or repos.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.AUTO_RESOLVE_FROM_USER_LOCAL_STATE
Ordinary task-local lifecycle commands resolve the current task-workspace session authority from user-local `kimura` state for the current task workspace when explicit credential routing is not provided.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.LAUNCHED_CONTEXT_EXPORTS_SESSION_ID_INSTEAD_OF_CREDENTIAL_PATH
Launched `task work` and `task review` contexts export a task-workspace session id for ordinary lifecycle authority instead of handing child processes a direct session-credential file path.
*/

/**
@spec TASK_WORKSPACE.CREDENTIALS.LAUNCHED_CONTEXT_RESOLVES_WORKSPACE_ROOT_WITHOUT_JJ_DISCOVERY
Ordinary task-local lifecycle commands running inside a launched task work context resolve the active task-workspace root from `kimura`'s launched task context instead of depending on ambient `jj workspace list` discovery.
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
@spec TASK_WORKSPACE.RECOVERY.TASK_FORK_PRESERVES_IMMUTABLE_CONTRACT
`task fork` preserves the immutable task contract while creating a distinct task identity.
*/

/**
@spec TASK_WORKSPACE.RECOVERY.TASK_FORK_SUPPORTS_CONTINUATION_WHEN_AUTHORITY_IS_LOST
If ordinary task-workspace authority is lost, `task fork` is the normal continuation path until a human recovers or closes the stranded original task.
*/

/**
@spec TASK_WORKSPACE.RECOVERY.TASK_FORK_SUPPORTS_PARALLEL_SOLUTIONING
`task fork` is the normal primitive for parallel isolated solution paths on the same task contract.
*/

/**
@spec TASK_WORKSPACE.RECOVERY.FORK_PROVENANCE_LIVES_ON_TASKS
Task fork provenance lives on the task files themselves so fork ancestry can be reconstructed from live and archived tasks without a centralized lineage registry.
*/

/**
@spec TASK_WORKSPACE.RECOVERY.TASK_FORK_IS_NOT_FOR_METADATA_EDITS
`task fork` preserves the task contract exactly and is not the path for editing task metadata.
*/

/**
@group TASK_WORKSPACE.AUTHORITY_RECOVERY
Human-only exceptional authority-recovery path for stranded task-workspace state.
*/

/**
@spec TASK_WORKSPACE.AUTHORITY_RECOVERY.HUMAN_ONLY_RECOVERY_AUTHORITY_LIVES_IN_USER_LOCAL_XDG_STATE
Human-only recovery authority for stranded task-workspace state lives in the user-local XDG `kimura` state root rather than repo-local state.
*/

/**
@spec TASK_WORKSPACE.AUTHORITY_RECOVERY.FORCE_OPERATIONS_READ_RECOVERY_KEY_FROM_STDIN
Recovery-authorized forced task operations read the human-only recovery key from stdin rather than from ordinary task-session routing.
*/

/**
@spec TASK_WORKSPACE.AUTHORITY_RECOVERY.MISSING_STDIN_KEY_GUIDES_TO_RESOLVED_XDG_KEY_PATH
Forced task operations without a valid recovery key on stdin fail with guidance that includes the exact resolved XDG recovery-key path and shell-redirection syntax.
*/

/**
@spec TASK_WORKSPACE.AUTHORITY_RECOVERY.FORCE_REVOKES_STRANDED_TASK_WORKSPACE_AUTHORITY
Human-only recovery authority can force-revoke stranded task-workspace lease and session authority when the ordinary session key is lost.
*/

/**
@spec TASK_WORKSPACE.AUTHORITY_RECOVERY.CANNOT_AUTHORIZE_ORDINARY_LOCAL_EXECUTION
Human-only recovery authority cannot stand in for ordinary `do`, `try`, `done`, or task-approval execution authority.
*/

/**
@spec TASK_WORKSPACE.AUTHORITY_RECOVERY.CANNOT_MUTATE_IMMUTABLE_TASK_CONTRACT
Human-only recovery authority cannot mutate immutable task metadata or acceptance contract.
*/

/**
@spec TASK_WORKSPACE.AUTHORITY_RECOVERY.FORCE_CLOSE_DOES_NOT_SYNTHESIZE_ORDINARY_PROGRESS
Recovery-authorized forced task operations do not synthesize `done`, acceptance progress, review progress, or ordinary local execution history while closing stranded runtime state.
*/

/**
@group TASK_WORKSPACE.HARNESS
Harness and policy boundary for task workspaces.
*/

/**
@spec TASK_WORKSPACE.HARNESS.TASK_ENVIRONMENT_IS_POLICY_SHAPED_FILESYSTEM_VIEW
@planned
A task environment is a policy-shaped filesystem view rather than a total leased-workspace lockdown, so the launch boundary may expose narrowly granted non-workspace surfaces when real work requires them.

@spec TASK_WORKSPACE.HARNESS.PRESERVES_SAME_MACHINE_TOOLING_BY_DEFAULT
@planned
Task environments preserve the feel of working on the same host machine by default, so normal host toolchains and machine-level developer workflows remain available unless a narrower task policy explicitly withholds them.

@spec TASK_WORKSPACE.HARNESS.POLICY_CAN_GRANT_NAMED_SIDE_SURFACES
@planned
Task-environment policy may grant named side-surface classes such as build outputs, tool caches, scratch space, simulator or device artifacts, or selected external folders instead of forcing all legitimate work through the leased workspace root alone.

@spec TASK_WORKSPACE.HARNESS.ORTHOGONAL_TO_FULL_MACHINE_ISOLATION
@planned
Task environments are orthogonal to full container-style machine isolation: they primarily separate repo code view, task scratch, and workflow authority rather than trying to emulate a wholly different computer.
*/

/**
@spec TASK_WORKSPACE.HARNESS.KIMURA_DOES_NOT_ENFORCE_REPO_LOCAL_STATE_SANDBOX
`kimura` core does not enforce an additional sandbox over repo-local `.kimura/` state.
*/
