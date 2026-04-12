/**
@group LOCAL.DO
Linear local execution behavior.

@spec LOCAL.DO.FROM_ACTIVE_TRY_RESETS_TO_ORIGIN
Opening a fresh do from an active try archives that try and resets the working copy to the try origin.

@spec LOCAL.DO.REQUIRES_ACTIVE_SESSION_CREDENTIAL
Opening a do requires an active task workspace session credential.
*/

/**
@group LOCAL.TRY
Speculative local execution behavior.

@spec LOCAL.TRY.IDS_ARE_MONOTONIC_PER_TASK
Archived try ids stay monotonic within a task and restart for a different task.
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
*/

/**
@spec LOCAL.DONE.PRESERVES_TASK_WORKSPACE_LEASE
Closing an active do ends the current local execution cycle without giving up the surrounding task-workspace lease.
*/

/**
@spec RETRIEVAL.DO_PACKET_INCLUDES_TASK_CONTEXT_AND_INTENT
Opening a do emits a retrieval packet that includes task context and local intent.
*/

/**
@spec RETRIEVAL.DO_PACKET_INCLUDES_RELEVANT_LOCAL_ANCHORS
Opening a do includes relevant nearby code, test, or document anchors when they are available.

@planned
*/
