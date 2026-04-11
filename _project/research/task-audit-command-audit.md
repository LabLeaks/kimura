# Task Audit Command Audit

Legacy filename note:
- product terminology and implementation have moved to `task review` / `task signoff`
- this note is now historical context from the pre-rename audit pass, not canonical current command documentation

## Purpose

This audit compares the current `task audit` implementation against the now-locked product contract:
- `task review` is the intended user-facing review entrypoint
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
- verify current `jj.change_id` against the audited target

## Main Gaps Against The Product Contract

### 1. Task-state drift binding was too narrow

This is the biggest gap.

The first hardening slice now checks that the pass artifact's target `jj` change id still matches the current task state.

Spec implication:
- a pass should attest to a specific audited task state
- if that state changes afterward, `task close` should reject until re-audited

Remaining problem:
- change-id drift is now covered
- audit-relevant task-contract drift was still not bound before the next hardening slice

Result:
- a stale pass artifact can still verify after task work changes

Current status:
- the immediate `jj.change_id` comparison is landed
- the next hardening slice should bind pass artifacts to a digest of the audit-relevant task contract

### 2. Audit-relevant task-contract binding

Current artifact binds:
- task id
- acceptance id
- auditor profile
- target change ids
- reviewed refs
- verdict
- summary
- timestamp

It should bind, at minimum:
- task title/description
- planned work
- task context refs/guidance
- the audited acceptance item's id/type/description/auditor profile

Consequence:
- task metadata can drift in meaningful ways without invalidating the artifact, as long as the basic ids still match

### 3. `task audit` still needed a standard review packet

The current command surface requires the caller to provide:
- verdict
- summary

That makes sense for a human reviewer, but the implementation needed to more clearly model:
- gathering a standard audit packet
- presenting the exact audited state clearly
- keeping the same packet understandable to both human reviewers and agents

So while the command name is correct, the product ergonomics are still too thin.

### 4. Fail-artifact semantics need a durable archive

Current implementation allows `--verdict fail`, but close only cares about a verified pass artifact.

Locked product direction:
- failed audits should preserve reviewer reasoning strongly enough to guide the next iteration
- that feedback should live in a separate persisted audit archive
- later retrieval/context construction may inject it as supplemental refinement input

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

4. Bind pass artifacts to an audit-contract digest, not the whole task file.
5. Define the durable shape for failed-audit feedback and how it feeds later context packets.
6. Move the signing secret out of repo-local state into the per-user XDG `tjj` state root.
7. Keep refining `task audit` UX so the same surface is comfortable for both human and agent auditors.

## Bottom Line

The current command is directionally correct in shape, but not yet strong enough in verification semantics.

Today it is best described as:
- a signed audit surface with real state binding, but still with follow-on UX and feedback-archive work

It is not yet fully:
- a state-attesting audit surface whose pass is invalidated by later task-state drift
