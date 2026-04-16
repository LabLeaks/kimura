/**
@group LIFECYCLE.TASK_ACCEPT
Task-accept behavior.

@spec LIFECYCLE.TASK_ACCEPT.NO_CONTRACT_ACCEPTS_WITH_NOTE
Accepting a task with no acceptance contract succeeds and records the provided note.

@spec LIFECYCLE.TASK_ACCEPT.REJECTS_ACCEPT_WHILE_LOCAL_EXECUTION_ACTIVE
Accepting a task is blocked while that task has active local do or try execution open in its task workspace.

@spec LIFECYCLE.TASK_ACCEPT.ACCEPTED_TASKS_REJECT_NEW_LOCAL_EXECUTION
Accepted tasks reject new do and try execution.

@spec LIFECYCLE.TASK_ACCEPT.ACCEPTED_TASKS_REJECT_STALE_LOCAL_EXECUTION_CONTINUATION
Accepted tasks reject stale done or undo continuation from a local execution session that predates acceptance.

@spec LIFECYCLE.TASK_ACCEPT.DESCENDANTS_MUST_ROLL_UP_BEFORE_PARENT_ACCEPTS
Accepting a task is blocked until accepted descendants are rolled up into the parent chain.

@spec LIFECYCLE.TASK_ACCEPT.REQUIRES_CURRENT_TASK_CHECK
Accepting a task with an acceptance contract requires a prior task check for the current task state.

@spec LIFECYCLE.TASK_ACCEPT.REJECTS_STALE_TASK_CHECK_AFTER_TASK_STATE_CHANGE
Accepting a task rejects a previously checked state when the task state changes afterward.

@spec LIFECYCLE.TASK_ACCEPT.FAILED_ACCEPT_DOES_NOT_MUTATE_CLOSEOUT_NOTE
A failed accept attempt does not overwrite an existing closeout note.

@spec LIFECYCLE.TASK_ACCEPT.REQUIRES_PRIVILEGED_APPROVAL_FOR_REVIEW_ITEMS
Accepting a task stays pending until each required review item has a valid privileged approval for the current checked state.

@spec LIFECYCLE.TASK_ACCEPT.REJECTS_TAMPERED_PRIVILEGED_APPROVAL
Accepting a task rejects a tampered privileged approval artifact.

*/

/**
@group LIFECYCLE.TASK_CHECK
Task-check behavior.

@spec LIFECYCLE.TASK_CHECK.RUNS_WITHOUT_ACCEPTING
Running task check evaluates the declared checks without accepting the task.

@spec LIFECYCLE.TASK_CHECK.RENDERS_FAILED_CHECK_REASONS
Running task check renders the failed check ids together with their failure reasons instead of collapsing all failures to anonymous failed status.

@spec LIFECYCLE.TASK_CHECK.RUNS_CHECK_COMMANDS_IN_TASK_WORKSPACE
Running task check executes check commands in the task workspace context for that task instead of in the caller's ambient current directory.

@spec LIFECYCLE.TASK_CHECK.RENDERS_CHECK_PACKETS_FOR_REVIEW_ITEMS
Running task check renders check packets for required review items.

@spec LIFECYCLE.TASK_CHECK.MATERIALIZES_REVISION_PACKET_FOR_NEXT_ATTEMPT
Running task check that leaves the task not ready to accept materializes a revision packet for the next work attempt and surfaces its path in the check output.

@spec LIFECYCLE.TASK_CHECK.RECORDS_CURRENT_TASK_STATE_DIGEST
Running task check records a digest for the current task state so later acceptance can require the exact checked state.

@spec LIFECYCLE.TASK_CHECK.PRIVILEGED_PATH_ATTESTS_REVIEW_ITEMS
Running task check from a privileged approval path attests required review items for the current checked state.

@spec LIFECYCLE.TASK_CHECK.PRIVILEGED_PATH_BINDS_REVIEW_ITEMS_TO_CURRENT_VCS_TARGET
Running task check from a privileged approval path binds required review items to the current JJ change and current Git commit for that checked state.

@spec LIFECYCLE.TASK_CHECK.ORDINARY_PATH_LEAVES_PRIVILEGED_APPROVAL_PENDING
Running task check without privileged approval access leaves review items pending instead of attesting them.
*/

/**
@group LIFECYCLE.TASK_SPEC_LINKAGE
Task/spec linkage behavior.
*/

/**
@spec LIFECYCLE.TASK_SPEC_LINKAGE.TASKS_CAN_REFERENCE_SPECIAL_SPEC_IDS
@planned
Tasks can declare one or more `special` spec ids as explicit contract references.
*/

/**
@spec LIFECYCLE.TASK_SPEC_LINKAGE.TASK_CHECK_SURFACES_REFERENCED_SPEC_IDS
@planned
Running `task check` surfaces the task's referenced `special` spec ids alongside the check and review workflow for that task.
*/

/**
@spec LIFECYCLE.TASK_SPEC_LINKAGE.TASK_ACCEPT_CLOSES_AGAINST_REFERENCED_SPEC_SCOPE
@planned
Accepting a task with referenced `special` spec ids closes against the checked state for that referenced contract scope instead of ignoring the linkage at acceptance time.
*/

/**
@spec REVIEW.IMMUTABLE_TASK_CONTRACT_MUTATION_IS_REJECTED
Direct mutation of a frozen task contract is rejected by the task surface.
*/

/**
@group APPROVAL
Privileged approval model.
*/

/**
@group APPROVAL.SECRET
Privileged task-approval secret model.

@spec APPROVAL.SECRET.LIVES_IN_USER_LOCAL_XDG_STATE
Privileged task-approval secret lives in the user-local XDG `kimura` state root rather than repo-local state.

@spec APPROVAL.SECRET.EMPTY_OVERRIDE_FAILS_CLOSED
An explicit empty privileged approval secret override is rejected instead of silently falling back to the ambient XDG state secret.

@spec APPROVAL.SECRET.EMPTY_SECRET_FILE_FAILS_CLOSED
Privileged review attestation fails closed when the resolved review signing secret file exists but contains no secret material.

@spec APPROVAL.REQUIRES_PRIVILEGED_APPROVAL_PATH
Attesting required review items during task check requires a privileged approval path with access to the approval secret instead of an ordinary coding path.
*/
