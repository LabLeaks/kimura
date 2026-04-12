# Backlog

This is the unified live backlog for `tjj`.

## Operating Rule

For every backlog item:
- define the exact spec surface before implementation
- verify the touched behavior against the spec after implementation
- add or extend automated coverage for the touched contract
- checkpoint in `jj` at meaningful boundaries

## Current Priority

1. Research and define macOS task-world embodiment.
   - Canonical spike: `_project/research/task-world-macos-spike.md`
   - This is a product-critical UX requirement, not deferred polish.
   - Canonical requirements doc: `_project/prds/task-world-runtime.md`
   - Confirmed so far:
     - humans and agents both need session-level task-world embodiment
     - explicit task-world paths are cleaner than concealed host-path illusion
     - parallel sessions make this a session-scoped embodiment problem, not a single global mount problem
     - mounted macOS task-world paths are technically possible, but not yet shown to be worth the complexity
   - Current direction:
     - keep `tjj` as the authority for task/workspace state
     - use explicit task-world paths as the execution model
     - route humans, agents, and subagents there through the launcher/harness boundary
     - enforce correctness through task-world capability validation and watcher rollback
     - treat raw `jj workspace` directories as substrate only, not final UX
     - treat Codex harness routing as a first-class design target, not an afterthought
   - Active research tracks:
     - macOS filesystem semantics:
       - only continue mounted-path research if it adds clear value without path confusion
       - if continued, fix or suppress macOS `._*` sidecar pollution in the mounted task world
       - if continued, understand and suppress `.jj` lock/temp-file churn such as `._working_copy.lock` and `.fuse_hidden*`
       - if continued, keep testing real repo-tool behavior inside the mounted task world, especially `jj`, editors, and watchers
     - parallel session embodiment:
       - define the explicit-path parallel-session model
       - define how humans, agents, and subagents each get the correct task-world path concurrently
     - Codex integration:
       - define the Codex-specific task-world routing model for default per-call tool execution versus PTY sessions
       - keep that model valid for nested Codex subagents too, since they appear to use the same default per-call harness execution pattern
     - watcher / authorization model:
       - replace the current simple lease mental model with a task-world session capability
       - bind authorization to the active `do` or specific try in the correct task world
       - make wrong-task-world writes restore immediately even when the task has an active `do` or try elsewhere
     - architecture boundary:
       - define the split between `tjj` core state and task-world launcher/runtime responsibilities
   - Immediate order:
     - define the explicit-path task-world routing model
     - define the do/try-scoped capability model and watcher validation path
     - define parallel-session behavior for humans, agents, and subagents
     - only then decide whether mounted-path/FUSE research is still worth continuing

2. Decide the final task-home model.
   - Current behavior is better but still not fully settled:
     - existing task homes are reused
     - starting an unbound task from a non-home raw workspace creates a dedicated task home
     - managed task-home `do` / `try` / `done` now resolve and update the correct underlying `jj` workspace
   - Decision still needed:
     - task homes should remain dedicated managed homes for every task
     - the remaining question is how the macOS task-world runtime maps onto those homes
   - After that decision:
     - finish aligning `.tjj/workspaces/` so it reflects substrate/runtime state rather than driving the product model
     - keep spec tests aligned with the final task-home contract

3. Finish the rollup contract.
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

4. Extend the spec harness toward full product coverage.
   - Keep `scripts/smoke_cli.sh` green.
   - Keep expanding Rust-native integration coverage toward the full spec, not just the currently changing slice.
   - Highest-value remaining areas:
     - richer retrieval-packet anchors
     - deeper rollup behavior and follow-on rollup UX
     - full task-home/workspace behavior after the final task-home decision
     - realistic privileged review/signoff rehearsal

5. Harden the review/signoff operating path.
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

6. Continue watcher hardening and operational rehearsal.
   - Keep restore-after-write behavior predictable.
   - Keep watcher failure paths fail-closed.
   - Deleting or damaging `.tjj` state must not short-circuit enforcement.
   - Rehearse stricter flows in the dedicated testbed before self-hosting.

7. Keep pruning surviving technical debt that is still worth carrying.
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
