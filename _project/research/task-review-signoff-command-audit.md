# Task Review And Signoff Command Audit

This audit compares the current review/signoff implementation against the locked product contract:
- `task review` is the user-facing review entrypoint
- `task signoff` is the privileged signing step
- both must work cleanly for human and agent review paths
- any later task-state drift must invalidate a pass before `task accept`

## Current Surface

Current command shape:
- `kimura task review <task-id> <review-id>`
- `kimura task signoff <task-id> <review-id> --summary ... --verdict pass|fail [--reviewer-profile ...]`

Current implementation does:
- require that the target acceptance item is of type `review`
- choose a reviewer profile from CLI override, acceptance item, or repo default
- capture current `jj` change id and current Git commit
- copy `task.context.refs` into `reviewed_refs`
- sign an artifact with HMAC over that payload

Current accept-time verification does:
- re-read the artifact
- verify signature
- verify task id / acceptance id / reviewer profile / verdict / some non-empty fields
- verify current `jj.change_id` against the reviewed target

## Main Gaps Previously Identified

### 1. Task-state drift binding was too narrow

The initial hardening slice only checked whether the pass artifact's target `jj` change id still matched current task state.

Spec implication:
- a pass should attest to a specific reviewed task state
- if that state changes afterward, `task accept` should reject until re-review

Current status:
- immediate `jj.change_id` comparison is landed
- contract-digest binding is now also landed

### 2. Review-relevant task-contract binding

The current artifact now binds:
- task id
- review id
- reviewer profile
- target change ids
- reviewed refs
- verdict
- summary
- timestamp
- review-contract digest

That digest should continue to cover:
- task title/description
- planned work
- task context refs/guidance
- the reviewed acceptance item's id/type/description/reviewer profile

### 3. `task review` needs a standard packet

The surface must clearly model:
- gathering a standard review packet
- presenting the exact reviewed state clearly
- keeping the same packet understandable to both human reviewers and agents

This is now the correct product framing even if future UX polish remains.

### 4. Fail-signoff semantics need a durable archive

Current implementation allows `--verdict fail`, and failed signoffs are stored separately.

Locked product direction:
- failed review output should preserve reviewer reasoning strongly enough to guide the next iteration
- that feedback should live in a separate persisted archive
- later retrieval/context construction may inject it as supplemental refinement input

## What Is Good

- `task review` exists as a distinct command instead of hiding review inside accept
- review acceptance items are typed and explicit
- `task review` and `task signoff` both reject non-review acceptance items
- signature verification is real, not cosmetic
- artifacts include change-target information and reviewer-facing summary data
- failed signoffs have a separate persisted archive path

## Recommended Ongoing Tightening

1. Keep review packet rendering equally usable for humans and agents.
2. Keep accept-time verification strict on state drift and contract drift.
3. Keep the signing secret out of repo-local state and inside the per-user XDG `kimura` state root.
4. Keep signer separation as an external agent-policy/sandbox guarantee, not a fake CLI identity check.

## Bottom Line

The current command model is now directionally correct:
- `task review` prepares the state to review
- `task signoff` attests pass/fail over a concrete task state
- `task accept` verifies required signoffs and never signs

The remaining work is mainly UX hardening and evidence-quality improvement, not command-boundary confusion.
