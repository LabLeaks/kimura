# PRD: Acceptance Contract And Review Model

## Status

Accepted

## Why This Exists

The old `acceptance` / `audit` language blurred together three different things:
- programmatic gating
- human or agent review
- privileged signed attestation

That made the user-facing model too vague and too bureaucratic.

The clearer product model is:
- `task check` for non-closing programmatic evaluation
- `task review` for human or agent review packet generation/evaluation
- `task signoff` for the privileged signing step
- `task accept` as adjudication only

This PRD also closes the main tamper hole:
- an executor must not be able to remove required checks or reviews from a task and then close it without invalidating the task record

## Locked Decisions

### 1. Each task has an acceptance contract

Decision:
- a task may declare required checks, required reviews, both, or neither

Meaning:
- checks are programmatic acceptance gates
- reviews are signed human/agent acceptance gates
- `task accept` requires whatever the task's acceptance contract declares

### 1a. The task contract is immutable after creation

Decision:
- the task contract is immutable after creation

Task contract includes:
- title
- description
- planned work
- context
- acceptance contract

Meaning:
- if the contract is wrong, create a new task and cancel the old one
- the original task remains the honest record of the work attempted against that contract
- adding subtasks is still allowed because graph growth around a task is not the same thing as mutating that task's contract

### 2. `task check` is the programmatic surface

Decision:
- `task check` is the non-closing programmatic evaluation surface

Meaning:
- it runs the task's declared checks
- it reports pass/fail state
- it does not accept the task

### 3. `task review` is the human/agent review surface

Decision:
- `task review` is the user-facing human/agent review entrypoint

Meaning:
- it evaluates a specific review requirement against the current task state
- it renders the canonical review packet for human or agent consumption
- it does not sign

### 3a. `task signoff` is the privileged signing surface

Decision:
- `task signoff` is the only command that emits a signed review artifact

Meaning:
- it runs only in the privileged signer path
- a normal coding/execution agent must not be able to invoke it
- a normal coding/execution agent must not be able to read the signing secret and forge the signature programmatically
- it may record pass/fail with reviewer reasoning against the current review packet/state

### 4. `task accept` is adjudication only

Decision:
- `task accept` is adjudication only

Meaning:
- it verifies that all required checks and reviews are satisfied
- it may run required checks directly
- it never signs on its own
- if a required review is still missing, it should render or point to the canonical review packet rather than pretending the task is acceptable

### 5. Cancel-and-recreate replaces amendment flow

Decision:
- do not support in-place task-contract amendment

Meaning:
- if the task contract must change, create a new task and cancel the old one
- do not add signed amendment machinery for this product slice

### 6. Review signing secrets remain outside repo-local state

Decision:
- signing secrets live in the per-user XDG `tjj` state root

Meaning:
- repo-local files must not hold the signing secret
- privileged review signing stays outside normal execution paths

### 7. Parent cancel should handle descendant cleanup coherently

Decision:
- canceling a parent should not force the user to manually chase the subtree

Meaning:
- descendants with no execution history may be deleted
- descendants with execution history must be archived
- if any descendant has execution history, the canceled parent must also be archived even if the parent itself has no local history
- this keeps the archived tree honest and avoids partial orphan cleanup work for the user

## Product Contract

The resulting contract is:

- tasks may require checks, reviews, both, or neither
- `task check` is the programmatic preflight surface
- `task review` is the human/agent review packet surface
- `task signoff` is the privileged signing surface
- `task accept` verifies the declared acceptance contract and accepts only when it is satisfied
- the task contract is immutable after creation
- if the task contract is wrong, create a new task and cancel the old one
- failed review feedback is persisted separately and may feed later execution context
- canceling a parent handles descendants recursively without forcing manual cleanup passes

## Non-Goals

This slice should not:
- let normal execution agents rewrite task contracts in place
- collapse review into close
- let normal execution agents invoke the signing step
- let normal execution agents read the signing secret
- make `task check` itself a closing command
- store signing secrets in repo-local state

## Parking Lot

- Review may eventually need optional process evidence, not just code-state evidence.
- This requires two separate deliverables:
  - a core `tjj` attachment slot or contract for process evidence
  - per-agent-harness plugin support that captures and shapes agent-specific evidence into that slot
- Candidate examples:
  - exact agent outputs
  - tool-use traces
  - evidence that web research or other required process actually happened
- This is primarily a review concern, not part of the base task contract itself.
- Keep it deferred because raw process capture and piping can become too heavyweight and are agent-runtime-specific.
- Boundary:
  - core `tjj` should not try to standardize capture mechanics for every agent
  - plugins should own harness integration, output capture, and evidence shaping
- Likely retention shape if adopted:
  - keep heavyweight process evidence only through review
  - if review fails, preserve a compact durable summary of the process failure in the archived review feedback

## Implementation Follow-On

1. Update `_project/SPEC.md` terminology from acceptance/audit toward check/review.
2. Define the minimum durable immutable-task-contract digest shape for enforcement.
3. Keep the CLI surface on `task review` plus `task signoff`; do not reintroduce `task audit`.
4. Add a first-class `task check` command instead of leaving it deferred.
5. Align cancel behavior with subtree archive/delete semantics.
