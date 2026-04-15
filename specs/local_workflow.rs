/**
@group LOCAL.DO
Linear local execution behavior.

@spec LOCAL.DO.CHECKPOINT_IDS_ARE_MONOTONIC_PER_TASK
Durable do checkpoints use monotonic task-scoped logical ids so later try branches and status surfaces can refer to mainline do nodes explicitly.

@spec LOCAL.DO.CHECKPOINTS_FORM_THE_MAINLINE
Durable do checkpoints form the task's single linear mainline execution history instead of a second branching structure beside try.

@spec LOCAL.DO.FROM_ACTIVE_TRY_RESETS_TO_ORIGIN
Opening a fresh do from an active try archives that try and resets the working copy to the try origin.

@spec LOCAL.DO.REQUIRES_ACTIVE_SESSION_CREDENTIAL
Opening a do requires an active task workspace session credential.

@spec LOCAL.DO.RENDERS_LIGHTWEIGHT_EXECUTION_HEADER
Opening a do renders a lightweight execution header with task identity, mode, current local intent, and current jj binding instead of replaying the full task context brief.

@spec LOCAL.DO.PROJECTS_INTENT_INTO_JJ_DESCRIPTION
Opening the first active do in a leased task workspace projects that do intent into the current JJ change description.

@spec LOCAL.DO.TITLE_IS_IMMUTABLE_WITHIN_OPEN_SCOPE
An open do keeps its original title or intent; changing the mainline scope requires closing it and opening a new do.
*/

/**
@group LOCAL.TRY
Speculative local execution behavior.

@spec LOCAL.TRY.REQUIRES_ACTIVE_SESSION_CREDENTIAL
Opening a try requires an active task workspace session credential.

@spec LOCAL.TRY.IDS_ARE_MONOTONIC_PER_TASK
Archived try ids stay monotonic within a task and restart for a different task.

@spec LOCAL.TRY.RECORDS_EXPLICIT_PARENT_NODE_IDENTITY
Each archived try records the single logical parent node it branched from as `task`, `do:<id>`, or `try:<id>` instead of relying on inferred topology.

@spec LOCAL.TRY.RENDERS_LIGHTWEIGHT_EXECUTION_HEADER
Opening a try renders the same lightweight execution header shape as do, scoped to speculative execution instead of replaying the full task context brief.

@spec LOCAL.TRY.CAN_BRANCH_FROM_DO_OR_TRY
Try can branch from the current do or from another try so speculative local execution forms a single-parent tree rooted in the task's mainline do history.

@spec LOCAL.TRY.ARCHIVED_TRIES_FORM_A_SINGLE_PARENT_TREE
Archived tries form a single-parent speculative tree rooted at the task mainline instead of a DAG with multi-parent lineage.
*/

/**
@group LOCAL.DO_TRY
Archived-try promotion behavior.

@spec LOCAL.DO_TRY.ARCHIVED_TRY_PROMOTION_RESTORES_CONTENT
Promoting an archived try into do restores the archived content and task binding.
*/

/**
@group LOCAL.DONE
Local checkpoint-closing behavior.

@spec LOCAL.DONE.RECORDS_DURABLE_CHECKPOINT
Closing an active do records a durable checkpoint while keeping the task open.

@spec LOCAL.DONE.REQUIRES_VALID_SIGNED_AUTHORIZATION
Closing an active do requires a valid signed local execution authorization state for that task workspace.
*/

/**
@spec LOCAL.DONE.PRESERVES_TASK_WORKSPACE_LEASE
Closing an active do ends the current local execution cycle without giving up the surrounding task-workspace lease.
*/

/**
@group LOCAL.UNDO
Current-do rollback behavior.

@spec LOCAL.UNDO.DISPOSES_ONLY_THE_CURRENT_ACTIVE_DO
Undo disposes only the current active do and restores the task workspace to the do origin state instead of acting as a general history rewrite primitive.

@spec LOCAL.UNDO.KEEPS_ONE_REDOABLE_UNDONE_DO
Undo keeps exactly one redoable undone do for the task instead of accumulating multiple undone-do states.

@spec LOCAL.UNDO.REDOABLE_SLOT_RETAINS_THE_UNDONE_DO_METADATA
The one redoable undone do retains the undone do's logical id, title, origin state, and jj binding long enough for `redo` to restore that exact mainline scope.

@spec LOCAL.UNDO.NEW_DO_OR_TRY_CLEARS_REDOABLE_UNDONE_DO
Opening a new do or try clears the one redoable undone do instead of preserving old undone mainline scopes indefinitely.
*/

/**
@group LOCAL.REDO
Immediate mainline recovery after undo.

@spec LOCAL.REDO.RESTORES_THE_ONE_UNDONE_DO
`redo` restores the one redoable undone do for the task instead of selecting from an arbitrary set of undone do states.
*/
