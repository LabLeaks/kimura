# Task Audit Command Audit

## Purpose

This audit compares the current `task audit` implementation against the now-locked product contract:
- `task audit` is the user-facing audit entrypoint
- it must work for both humans and agents
- it must evaluate and sign a specific task state rather than merely flip approval bits
- any later task-state drift must invalidate the pass for close

## Current Implementation

Current command shape:
- `tjj task audit <task-id> <acceptance-id> --summary ... --verdict pass|fail [--auditor-profile ...]`

Current implementation does:
- require that the target acceptance item is of type `audited`
- choose an auditor profile from CLI override, acceptance item, or repo default
- capture current `jj` change id and current Git commit
- copy `task.context.refs` into `reviewed_refs`
- sign an artifact with HMAC over that payload

Current close-time verification does:
- re-read the artifact
- verify signature
- verify task id / acceptance id / auditor profile / verdict / some non-empty fields

## Main Gaps Against The Product Contract

### 1. No task-state drift invalidation

This is the biggest gap.

Current verification does **not** check that the artifact target still matches the current task state.

Spec implication:
- a pass should attest to a specific audited task state
- if that state changes afterward, `task close` should reject until re-audited

Current problem:
- `verify_pass_artifact()` checks that `artifact.target.jj_change_id` is present
- it does not compare it to the task's current `jj.change_id`
- it also does not compare the stored Git commit to current repo state

Result:
- a stale pass artifact can still verify after task work changes

Current status:
- the immediate `jj.change_id` comparison is now the first hardening slice to land
- broader task-metadata drift binding is still a follow-on question

### 2. No task-metadata binding beyond ids

Current artifact binds:
- task id
- acceptance id
- auditor profile
- target change ids
- reviewed refs
- verdict
- summary
- timestamp

It does not bind:
- a task-file snapshot or task-file hash
- acceptance description/status snapshot
- planned work / context guidance snapshot

Consequence:
- task metadata can drift in meaningful ways without invalidating the artifact, as long as the basic ids still match

### 3. `task audit` still behaves more like “write artifact” than “run evaluation”

The current command surface requires the caller to provide:
- verdict
- summary

That makes sense for a human reviewer, but the current implementation does not itself model:
- gathering a standard audit packet
- presenting the exact audited state clearly
- differentiating human review from agent-driven review

So while the command name is correct, the product ergonomics are still too thin.

### 4. Fail-artifact semantics are underdefined

Current implementation allows `--verdict fail`, but close only cares about a verified pass artifact.

Open product question:
- failed audits should preserve reviewer reasoning strongly enough to guide the next iteration
- the current system does not yet define how that feedback becomes durable task/local context
- pass-artifact verification is engine-critical, but fail feedback is still product-critical for refinement

This is not necessarily a close-time verification bug, but it is still unsettled product behavior.

## What Is Already Good

- `task audit` exists as a distinct command instead of hiding audit inside close
- audited acceptance items are typed and explicit
- signature verification is real, not cosmetic
- the artifact already includes change-target information and reviewer-facing summary data

## Recommended Contract Tightening

Minimum change needed to match the current product rule:

1. Pass verification must compare artifact target to current task state.
2. A changed `jj` change id after audit must invalidate close.
3. The command and render path should make clear that the audit is over a concrete task state, not just an acceptance id.

Likely follow-on hardening:

4. Decide whether to bind the artifact to a task-file hash or equivalent metadata digest.
5. Define the durable shape for failed-audit feedback and how it feeds later context packets.
6. Improve `task audit` UX so the same surface is comfortable for both human and agent auditors.

## Bottom Line

The current command is directionally correct in shape, but not yet strong enough in verification semantics.

Today it is best described as:
- a signed audit-artifact writer with some useful target metadata

It is not yet fully:
- a state-attesting audit surface whose pass is invalidated by later task-state drift
