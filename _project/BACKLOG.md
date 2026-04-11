# Backlog

This is the unified backlog for `tjj`.

## Operating Rule

For every backlog item:
- define the exact spec surface before implementation
- verify the touched behavior against the spec after implementation
- add or extend automated coverage for the touched contract
- checkpoint in `jj` at meaningful boundaries

## Current Priority

1. Rebase the workflow onto native `jj` primitives before further Rust-polish work.
   - Prefer wrapping native `jj` change, workspace, and recovery primitives over custom VCS-like state.
   - Preserve the task-first model from `_project/SPEC.md`.
   - Start with `do` / `try` / `done`, then task-home/workspace binding, then rollup and remaining command-family audits.
   - Use `docs/jj-surface-audit.md`, `docs/jj-do-try-audit.md`, and `docs/jj-tjj-mapping.md`.

2. Make `task start` fully task-first.
   - Landed improvement:
     - existing task homes are now reused
     - starting an unbound task from a non-home raw workspace now creates a dedicated task home
     - managed task-home `do` / `try` / `done` now resolve and update the correct underlying `jj` workspace instead of implicitly drifting back to the canonical root workspace
   - Remaining follow-on:
     - decide whether starting an unbound task from the canonical root/default workspace should remain a valid initial home or move to a dedicated managed-home model for every task
     - keep reworking `.tjj/workspaces/` so it reflects substrate/runtime state rather than driving the product model
     - keep spec tests aligned with the task-home contract

3. Remove residual bookmark schema/config/code from `tjj`.
   - The boundary decision is already locked:
     - `tjj` does not own bookmark workflows
     - `tjj` does not own publish/land/push/fetch/remotes
   - Remove:
     - task bookmark metadata
     - bookmark-prefix config
     - bookmark rendering/output
     - bookmark-focused product docs that imply a first-class surface
   - Keep only the general substrate statement that `jj`/Git own remote concerns.

4. Define and implement task rollup as the next task-first graph primitive.
   - Canonical design doc: `_project/prds/task-rollup-workflow.md`
   - Canonical substrate audit: `_project/research/task-rollup-substrate-audit.md`
   - First slice is landed:
     - top-level `tjj rollup <task-id>...`
     - accepted-only eligibility
     - descendant-before-parent rejection
     - common-parent rollup into the parent's live task change
     - configured-base rollup into a dedicated local rollup workspace
     - durable provenance records under `.tjj/rollups/`
   - Lock the distinction:
     - `rollup` is local task integration
     - `publish` is different and remains parked
   - Preserve the fractal subtask rule:
     - descendants close first
     - descendants roll up into parent before parent rolls up further
     - cancel cascades through descendant tasks
     - child tasks inherit parent context recursively by default
   - Keep the implementation thin over native `jj` graph operations.
   - Keep extending the contract around the landed slice:
     - keep refining rollup provenance in task status/show now that live subtasks and rolled-up descendants are surfaced separately
     - subtree/rollup cross-surface audit now lives in `_project/research/task-subtree-rollup-audit.md`
     - ancestor/descendant rollup-selection conflict handling may be dead defensive code under the current lifecycle and should be either justified or removed
   - Build full behavioral spec coverage around the rollup contract before calling it complete.

5. Continue tightening command/domain boundaries only where the structure will survive the `jj`-native pass.
   - Keep command parsing thin.
   - Keep domain logic out of render/CLI plumbing.
   - Keep `println!` at the edge, not in orchestration logic.
   - Landed cleanup:
     - task files and review artifacts now use explicit wire DTOs at persistence boundaries instead of reusing the same structs as both serde shape and runtime domain model
     - watch, lease, and local runtime state now also cross explicit wire DTO boundaries instead of serializing domain structs directly
     - rollup records, workspace-state records, and task-id state now also use explicit DTOs instead of direct domain-struct serialization
     - the `wire/` layer is now split by persisted surface instead of one monolithic `wire.rs`
     - local `do` / `try` / `done` now render through typed composite command renderers instead of stitching multi-block output in the command handlers
     - `task` and `init` command surfaces now also route user-facing output through render helpers instead of assembling multi-line output inline in command handlers
     - template command messaging now routes through render helpers instead of assembling repeated strings inline
     - watch add/remove/list now route through named render helpers instead of bare scope dumps from the command layer
     - review-artifact signature algorithm is now a typed internal enum rather than a raw string in the runtime model
     - stale prelaunch compatibility aliases and support notes have been removed where they no longer reflect current product truth
   - Remaining follow-on:
     - any remaining persisted support records should follow the same explicit DTO boundary when they become nontrivial enough to justify it
     - watch and other remaining non-local command surfaces should move onto the same narrower typed command-output renderers where that structure is worth keeping
     - keep scrubbing remaining stale terminology and historical support notes from non-canonical docs and scripts

6. Complete the command-surface audit, not just the product-boundary audit.
   - Do not assume prior deep dives on `do` / `try` / `done` and bookmark/publication settle the rest of the CLI.
   - Current task-graph command audit: `_project/research/task-graph-command-audit.md`
   - Already audited deeply enough to guide implementation:
     - `do` / `try` / `done`
     - task-home / `task start` mapping
     - `task create`
     - `task accept`
     - `task cancel`
     - watcher behavior invariants
     - template stdout/stderr contract
     - accept/review verification behavior
  - Broadly understood but still needing follow-on audit with the updated task/dependency model:
     - none in the core task command surfaces already split into explicit audits
   - After rollup, focus next on:
     - parent/subtask behavior across `task create|accept|show|status|cancel`
     - `task review`
     - `task signoff`
     - the watch command family as a command surface
   - Current audit note:
     - `task create` command audit now lives in `_project/research/task-create-command-audit.md`
     - `task accept` command audit now lives in `_project/research/task-accept-command-audit.md`
     - `task cancel` command audit now lives in `_project/research/task-cancel-command-audit.md`
     - `task status` / `task show` command audit now lives in `_project/research/task-view-command-audit.md`
     - `task status` / `task show` are now aligned on acceptance-language and split live subtasks from rolled-up descendants
     - rolled-up descendant provenance is now explicit in task views instead of disappearing into the archive layer
     - watch command-family audit now lives in `_project/research/watch-command-audit.md`
     - init command audit now lives in `_project/research/init-command-audit.md`

7. Extend the spec harness.
   - Keep `scripts/smoke_cli.sh` green.
   - Keep expanding Rust-native integration coverage toward the full spec, not just the currently changing slice.
   - Remaining high-value areas:
     - richer retrieval packet anchors
     - deeper rollup behavior and follow-on rollup UX
     - full task-home/workspace behavior after the task-first rewrite

8. Harden acceptance-contract, check, and review flow.
   - Canonical design doc: `_project/prds/close-contract-review-model.md`
   - Keep `tjj` verifying signed review artifacts only.
   - Rehearse the privileged review path in realistic setups.
   - Harden stale-pass rejection:
     - a changed task state after review must force re-review before accept
     - contract drift after review must also force re-review before accept
   - Define fail-feedback handling:
     - failed review output should be durable enough to feed the next task/local context packet
     - failed review output should be stored as a separate archived artifact, not merged into canonical task context
   - Move signing secrets out of repo-local state and into the user-local XDG `tjj` state root.
   - Implement the intended command split:
      - `task check` as the non-closing programmatic surface
     - `task review` as the packet-generation/review surface
     - `task signoff` as the privileged signing surface
     - `task accept` as adjudication that may run checks but never signs
   - Enforce immutable task contracts:
     - title/description/planned work/context/acceptance contract are immutable after creation
     - replacement happens by new-task creation plus old-task cancel, not by in-place amendment
   - Keep the review UX dual-mode:
     - usable by a human reviewer
     - usable by a privileged reviewer agent
   - Keep review rendering packet-shaped rather than artifact-shaped.
   - Enforce signer separation:
     - `tjj` keeps signing secrets out of repo-local state and verifies signatures
     - ordinary coding agents should be blocked from privileged signoff by agent policy/sandboxing
     - ship project-level agent-integration defaults for that policy, Codex first
   - Align cancel with subtree semantics:
     - non-started descendants may delete
     - started/history-bearing descendants must archive
     - if any descendant archives, the canceled parent must archive too

9. Continue watcher hardening and operational rehearsal.
   - Keep restore-after-write behavior predictable.
   - Keep watcher failure paths fail-closed.
   - Deleting or damaging `.tjj` state must not short-circuit enforcement.
   - Rehearse stricter flows in the dedicated testbed before self-hosting.

10. Maintain repo-local version-control discipline.
   - Use `jj` as the default local interface.
   - Keep Git compatibility.
   - Commit/checkpoint frequently at clean boundaries.

## Recently Landed

- CLI parsing now uses `clap`.
- Numeric task ids and task-scoped numeric try ids are landed.
- `task cancel` delete-vs-archive behavior is implemented and covered.
- `task cancel` now cascades through descendants recursively using the regular cancel/archive rules.
- `done` records durable task-local checkpoints.
- Archived try catalog metadata now lives in durable task metadata and points at native `jj` changes.
- `task accept` now refuses live descendant tasks recursively and descendants must roll up before parent acceptance.
- Close/review, template contract, and watcher invariants all have Rust-native integration coverage.
- The full `jj` / `tjj` substrate-to-product mapping is now documented.

## Deferred

- no deferred close-contract substitute currently documented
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
