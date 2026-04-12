/**
@group LIFECYCLE.TASK_ACCEPT
Task-accept behavior.

@spec LIFECYCLE.TASK_ACCEPT.NO_CONTRACT_ACCEPTS_WITH_NOTE
Accepting a task with no acceptance contract succeeds and records the provided note.

@spec LIFECYCLE.TASK_ACCEPT.ACCEPTED_TASKS_REJECT_NEW_LOCAL_EXECUTION
Accepted tasks reject new do and try execution.

@spec LIFECYCLE.TASK_ACCEPT.DESCENDANTS_MUST_ROLL_UP_BEFORE_PARENT_ACCEPTS
Accepting a task is blocked until accepted descendants are rolled up into the parent chain.

@spec LIFECYCLE.TASK_ACCEPT.RUNS_REQUIRED_CHECKS
Accepting a task runs required checks and records them as passed when they succeed.

@spec LIFECYCLE.TASK_ACCEPT.FAILED_CHECKS_BLOCK_ACCEPTANCE
Accepting a task fails without closing the task when a required check fails.

@spec LIFECYCLE.TASK_ACCEPT.REQUIRES_SIGNED_REVIEWS
Accepting a task stays pending until each required review has a valid signed pass artifact.

@spec LIFECYCLE.TASK_ACCEPT.REJECTS_TAMPERED_REVIEW_SIGNOFF
Accepting a task rejects a tampered review signoff artifact.

@spec LIFECYCLE.TASK_ACCEPT.REJECTS_STALE_SIGNOFF_AFTER_TASK_STATE_CHANGE
Accepting a task rejects a pass signoff when the task state changes after review.

@spec LIFECYCLE.TASK_ACCEPT.REJECTS_SIGNOFF_AFTER_REVIEW_CONTRACT_DRIFT
Accepting a task rejects a pass signoff when the reviewed task contract drifts after review.
*/

/**
@group LIFECYCLE.TASK_CHECK
Task-check behavior.

@spec LIFECYCLE.TASK_CHECK.RUNS_WITHOUT_ACCEPTING
Running task checks evaluates the declared checks without accepting the task.
*/

/**
@group LIFECYCLE.TASK_REVIEW
Task-review behavior.

@spec LIFECYCLE.TASK_REVIEW.RENDERS_PACKET_WITHOUT_SIGNING
Running task review renders the review packet without signing or accepting the task.

@spec LIFECYCLE.TASK_REVIEW.REJECTS_NON_REVIEW_ITEMS
Running task review rejects acceptance items that are not reviews.
*/

/**
@group LIFECYCLE.TASK_SIGNOFF
Task-signoff behavior.

@spec LIFECYCLE.TASK_SIGNOFF.FAIL_VERDICTS_WRITE_SEPARATE_FEEDBACK
Fail review signoffs write feedback into a separate failure archive instead of the pass artifact path.

@spec LIFECYCLE.TASK_SIGNOFF.REJECTS_NON_REVIEW_ITEMS
Task signoff rejects acceptance items that are not reviews.
*/

/**
@spec REVIEW.IMMUTABLE_TASK_CONTRACT_MUTATION_IS_REJECTED
Direct mutation of an immutable task contract is rejected by the task surface.
*/

/**
@group REVIEW.SIGNOFF_SECRET
Privileged review-signing secret model.

@spec REVIEW.SIGNOFF_SECRET.LIVES_IN_USER_LOCAL_XDG_STATE
Privileged review-signing secret lives in the user-local XDG `kimura` state root rather than repo-local state.

@planned
*/

/**
@spec REVIEW.SIGNOFF_REQUIRES_SEPARATE_PRIVILEGED_EXECUTION_PATH
Emitting a signed review artifact requires a separately privileged execution path from ordinary coding sessions.

@planned
*/
