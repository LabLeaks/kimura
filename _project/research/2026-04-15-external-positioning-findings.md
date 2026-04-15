# External Positioning Findings For `kimura`

## Status

Processed from `_project/inbox/`.

This note keeps the durable research findings from the earlier external-positioning
intake. Concrete future behavior that became specific enough for contract work
should live in `specs/` as local `@planned` claims, not here.

## Source Shape

The original intake reviewed:

- local repo state
- external workflow articles and discussions
- practitioner research on review gates, omission, and coordination
- adjacent multi-agent and workflow tools

## Durable Findings

### `kimura` should be framed as bounded execution, not orchestration theater

The strongest fit is a task-first execution runtime with:

- explicit checks
- explicit approvals
- recovery boundaries
- auditable local state

The external material did not strengthen the case for a loose generic
"multi-agent platform" pitch.

### Artifact consistency matters more than agent chatter

The recurring coordination problem is keeping:

- task definition
- execution
- review
- release

in sync through durable artifacts rather than relying on hidden memory or vague
prompt continuity.

### Omission and weak revision handoff are central workflow failures

The strongest workflow signal was not incoherence but:

- missing work
- systematic misses
- weak handoff from review output into the next attempt

That supports future work on structured execution packets and revision packets.

### Whole-system review catches different failures than narrow review

File-local review is not enough. Cross-cutting review surfaces matter and should
remain distinct from product-spec review and architecture review.

### Mixed-tool adoption is the default market reality

People want local leverage inside existing team systems:

- GitHub
- GitLab
- Linear
- Notion
- ordinary Git repos

That supports `kimura` staying compatible with mixed Git and `jj` workflows
rather than demanding team-wide migration.

### Inspectable artifacts beat hidden memory

The useful durable substrates remain:

- task state
- specs
- review packets
- process docs
- knowledge artifacts

That is a stronger direction for `kimura` than opaque memory-heavy orchestration.

## Follow-On Placement

The most concrete follow-on directions from this research are now split as:

- planned specs:
  - `LIFECYCLE.TASK_SPEC_LINKAGE.*`
- backlog items:
  - task/revision packet handoff
  - `kimura` x `special` task/spec linkage
  - mixed Git and `jj` adoption clarity
  - code-quality review automation adapted from `special`

Anything beyond those should be re-added to inbox only if it is new intake rather
than already-digested research.
