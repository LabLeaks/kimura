# Backlog

This is the unified live backlog for `tjj`.

## Operating Rule

For every backlog item:
- define the exact spec surface before implementation
- verify the touched behavior against the spec after implementation
- add or extend automated coverage for the touched contract
- checkpoint in `jj` at meaningful boundaries

## Current Priority

1. Decide the final task-home model.
   - Current behavior is better but still not fully settled:
     - existing task homes are reused
     - starting an unbound task from a non-home raw workspace creates a dedicated task home
     - managed task-home `do` / `try` / `done` now resolve and update the correct underlying `jj` workspace
   - Decision still needed:
     - should starting an unbound task from the canonical root/default workspace remain a valid initial home
     - or should every task always get a dedicated managed home
   - After that decision:
     - finish aligning `.tjj/workspaces/` so it reflects substrate/runtime state rather than driving the product model
     - keep spec tests aligned with the final task-home contract

2. Finish the rollup contract.
   - Canonical design doc: `_project/prds/task-rollup-workflow.md`
   - Canonical substrate audit: `_project/research/task-rollup-substrate-audit.md`
   - Canonical cross-surface audit: `_project/research/task-subtree-rollup-audit.md`
   - Landed already:
     - top-level `tjj rollup <task-id>...`
     - accepted-only eligibility
     - descendant-before-parent rejection
     - common-parent rollup into the parent's live task change
     - configured-base rollup into a dedicated local rollup workspace
     - durable provenance records under `.tjj/rollups/`
   - Remaining follow-on:
     - refine rollup provenance and rollup-readiness UX in task views
     - keep the implementation thin over native `jj` graph operations
     - build fuller behavioral coverage around the remaining rollup edges
   - Locked note:
     - ancestor/descendant rollup-selection conflict handling is retained as a defensive corruption guard, not a normal product path

3. Extend the spec harness toward full product coverage.
   - Keep `scripts/smoke_cli.sh` green.
   - Keep expanding Rust-native integration coverage toward the full spec, not just the currently changing slice.
   - Highest-value remaining areas:
     - richer retrieval-packet anchors
     - deeper rollup behavior and follow-on rollup UX
     - full task-home/workspace behavior after the final task-home decision
     - realistic privileged review/signoff rehearsal

4. Harden the review/signoff operating path.
   - Canonical design doc: `_project/prds/close-contract-review-model.md`
   - Landed already:
     - `task check`
     - `task review`
     - `task signoff`
     - `task accept`
     - immutable task contracts
     - XDG-local signing secret
     - stale-pass and contract-drift rejection
     - separate failed-review archive
   - Remaining follow-on:
     - rehearse the privileged review path in realistic setups
     - keep the review UX equally usable by human reviewers and privileged reviewer agents
     - integrate failed-review output into future task/local context packets in a disciplined way
     - ship project-level agent-integration defaults for signer separation, Codex first
   - Keep the boundary:
     - `tjj` verifies signed review artifacts
     - external agent policy/sandboxing enforces who may actually sign

5. Continue watcher hardening and operational rehearsal.
   - Keep restore-after-write behavior predictable.
   - Keep watcher failure paths fail-closed.
   - Deleting or damaging `.tjj` state must not short-circuit enforcement.
   - Rehearse stricter flows in the dedicated testbed before self-hosting.

6. Keep pruning surviving technical debt that is still worth carrying.
   - Only do command/domain cleanup that survives the `jj`-native direction.
   - Remaining worthwhile cleanup:
     - any persisted support records that become complex enough should cross explicit DTO boundaries
     - any remaining non-local command surfaces should move onto narrower typed renderers where that structure is worth keeping
     - keep scrubbing stale terminology and misleading historical notes from non-canonical docs and scripts

## Command-Surface Audit Status

Explicit audit notes now exist for:
- `_project/research/init-command-audit.md`
- `_project/research/task-create-command-audit.md`
- `_project/research/task-accept-command-audit.md`
- `_project/research/task-cancel-command-audit.md`
- `_project/research/task-view-command-audit.md`
- `_project/research/task-review-signoff-command-audit.md`
- `_project/research/task-graph-command-audit.md`
- `_project/research/watch-command-audit.md`

Already audited deeply enough to guide implementation:
- `do` / `try` / `done`
- task-home / `task start` mapping
- `task create`
- `task accept`
- `task cancel`
- `task status` / `task show`
- `task review`
- `task signoff`
- watcher behavior invariants
- template stdout/stderr contract
- init

Remaining command-family follow-on is no longer “missing audits”; it is the cross-surface work tracked above, especially:
- task-home finalization
- rollup completion
- review/signoff operational rehearsal

## Recently Landed

- CLI parsing now uses `clap`.
- Numeric task ids and task-scoped numeric try ids are landed.
- `task cancel` delete-vs-archive behavior is implemented and covered.
- `task cancel` now cascades through descendants recursively using the regular cancel/archive rules.
- `done` records durable task-local checkpoints.
- Archived try catalog metadata now lives in durable task metadata and points at native `jj` changes.
- `task accept` now refuses live descendant tasks recursively and descendants must roll up before parent acceptance.
- `task create`, `task accept`, `task cancel`, `task status`, and `task show` now all have explicit command-surface audits and direct Rust coverage for their main contracts.
- Close/review, template contract, and watcher invariants all have Rust-native integration coverage.
- The full `jj` / `tjj` substrate-to-product mapping is now documented.

## Deferred

- parking lot:
  - add a core `tjj` process-evidence slot to the task/review model
  - separately build per-agent-harness plugin support that can actually capture and shape process evidence into that slot
  - likely evidence examples:
    - exact agent outputs
    - tool-use traces
    - summarized execution traces that help a reviewer verify that required process actually happened
  - main use case:
    - review should be able to distinguish real research/tool use from unsupported claims or hallucinated process
  - boundary:
    - core `tjj` should only define the slot/attachment contract
    - capture, formatting, and harness plumbing are plugin-specific and will differ by agent/runtime
  - retention must stay disciplined:
    - likely keep heavyweight agent-process evidence only until acceptance review completes
    - on rejection, preserve a compact durable summary of what went wrong rather than indefinite raw transcript retention
