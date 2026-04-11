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
   - Prefer wrapping native `jj` change, workspace, bookmark, and recovery primitives over custom VCS-like state.
   - Preserve the task-first model from `_project/SPEC.md`.
   - Start with `do` / `try` / `done`, then task-home/workspace binding, then bookmark/publication flow.
   - Use `docs/jj-surface-audit.md`, `docs/jj-do-try-audit.md`, and `docs/jj-tjj-mapping.md`.

2. Make `task start` fully task-first.
   - Landed improvement:
     - existing task homes are now reused
     - starting an unbound task from a non-home raw workspace now creates a dedicated task home
   - Remaining follow-on:
     - decide whether starting an unbound task from the canonical root/default workspace should remain a valid initial home or move to a dedicated managed-home model for every task
     - keep reworking `.tjj/workspaces/` so it reflects substrate/runtime state rather than driving the product model
     - keep spec tests aligned with the task-home contract

3. Audit bookmark/publication flow against native `jj`.
   - Decision is now locked:
     - bookmarks and all remote concerns remain native `jj`/Git substrate
     - `tjj` does not wrap publish/land/push/fetch/remotes
   - Current audit note: `_project/research/bookmark-publication-audit.md`
   - Decision frame: `_project/prds/bookmark-publication-workflow.md`
   - Follow-on cleanup:
     - remove or de-emphasize bookmark-specific schema/config fields unless a concrete local-only use case appears
   - Parking lot:
     - publish remains a separate, deferred concept
     - if a future publish helper ever exists, it must come after rollup and remain distinct from it
     - actual remote push/fetch/remotes must still remain outside `tjj`

4. Define and implement task rollup as the next task-first graph primitive.
   - Canonical design doc: `_project/prds/task-rollup-workflow.md`
   - Canonical substrate audit: `_project/research/task-rollup-substrate-audit.md`
   - Add a dedicated substrate/spec audit before implementation hardens.
   - Lock the distinction:
     - `rollup` is local task integration
     - `publish` is different and remains parked
   - Preserve the fractal subtask rule:
     - descendants close first
     - descendants roll up into parent before parent rolls up further
   - Keep the implementation thin over native `jj` graph operations.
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
     - bookmark/publication boundary
     - watcher behavior invariants
     - template stdout/stderr contract
     - close/audit verification behavior
   - Broadly understood but still needing follow-on audit with the updated task/dependency model:
     - `init`
     - `task create`
     - `task show`
     - `task status`
     - `task cancel`
     - `task close`
   - After rollup, focus next on:
     - parent/subtask behavior across `task create|close|show|status|cancel`
     - `task audit`
     - `init`
     - the watch command family as a command surface

7. Extend the spec harness.
   - Keep `scripts/smoke_cli.sh` green.
   - Keep expanding Rust-native integration coverage toward the full spec, not just the currently changing slice.
   - Remaining high-value areas:
     - richer retrieval packet anchors
     - rollup behavior
     - full task-home/workspace behavior after the task-first rewrite

8. Harden audit flow.
   - Keep `tjj` verifying signed artifacts only.
   - Rehearse the privileged auditor path in realistic setups.
   - After the `jj`-native pass, add `task check` as a non-closing preflight surface for automated, auditor, or combined evaluation.

9. Continue watcher hardening and operational rehearsal.
   - Keep restore-after-write behavior predictable.
   - Rehearse stricter flows in the dedicated testbed before self-hosting.

10. Maintain repo-local version-control discipline.
   - Use `jj` as the default local interface.
   - Keep Git compatibility.
   - Commit/checkpoint frequently at clean boundaries.

## Recently Landed

- CLI parsing now uses `clap`.
- Numeric task ids and task-scoped numeric try ids are landed.
- `task cancel` delete-vs-archive behavior is implemented and covered.
- `done` records durable task-local checkpoints.
- Archived try catalog metadata now lives in durable task metadata and points at native `jj` changes.
- `task close` now refuses open descendant tasks recursively.
- Close/audit, template contract, and watcher invariants all have Rust-native integration coverage.
- The full `jj` / `tjj` substrate-to-product mapping is now documented.

## Deferred

- `task check`
  - useful, but deferred until after the `jj`-native pass
  - should remain sugar/preflight, not the core adjudication surface
