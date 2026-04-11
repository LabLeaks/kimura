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
     - closed-only eligibility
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
     - surface rollup provenance better in task status/show
     - decide whether parent close should require descendant rollup, not only descendant closure
   - Build full behavioral spec coverage around the rollup contract before calling it complete.

5. Continue tightening command/domain boundaries only where the structure will survive the `jj`-native pass.
   - Keep command parsing thin.
   - Keep domain logic out of render/CLI plumbing.
   - Keep `println!` at the edge, not in orchestration logic.

6. Complete the command-surface audit, not just the product-boundary audit.
   - Do not assume prior deep dives on `do` / `try` / `done` and bookmark/publication settle the rest of the CLI.
   - Current task-graph command audit: `_project/research/task-graph-command-audit.md`
   - Already audited deeply enough to guide implementation:
     - `do` / `try` / `done`
     - task-home / `task start` mapping
     - watcher behavior invariants
     - template stdout/stderr contract
     - close/review verification behavior
   - Broadly understood but still needing follow-on audit with the updated task/dependency model:
     - `init`
     - `task create`
     - `task show`
     - `task status`
     - `task cancel`
     - `task close`
   - After rollup, focus next on:
     - parent/subtask behavior across `task create|close|show|status|cancel`
     - `task review`
     - `task signoff`
     - `init`
     - the watch command family as a command surface

7. Extend the spec harness.
   - Keep `scripts/smoke_cli.sh` green.
   - Keep expanding Rust-native integration coverage toward the full spec, not just the currently changing slice.
   - Remaining high-value areas:
     - richer retrieval packet anchors
     - deeper rollup behavior and follow-on rollup UX
     - full task-home/workspace behavior after the task-first rewrite

8. Harden close-contract, check, and review flow.
   - Canonical design doc: `_project/prds/close-contract-review-model.md`
   - Keep `tjj` verifying signed review artifacts only.
   - Rehearse the privileged review path in realistic setups.
   - Harden stale-pass rejection:
     - a changed task state after review must force re-review before close
     - contract drift after review must also force re-review before close
   - Define fail-feedback handling:
     - failed review output should be durable enough to feed the next task/local context packet
     - failed review output should be stored as a separate archived artifact, not merged into canonical task context
   - Move signing secrets out of repo-local state and into the user-local XDG `tjj` state root.
   - Implement the intended command split:
      - `task check` as the non-closing programmatic surface
     - `task review` as the packet-generation/review surface
     - `task signoff` as the privileged signing surface
     - `task close` as adjudication that may run checks but never signs
   - Enforce immutable task contracts:
     - title/description/planned work/context/close contract are immutable after creation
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
- `task close` now refuses open descendant tasks recursively.
- Close/review, template contract, and watcher invariants all have Rust-native integration coverage.
- The full `jj` / `tjj` substrate-to-product mapping is now documented.

## Deferred

- no deferred close-contract substitute currently documented
