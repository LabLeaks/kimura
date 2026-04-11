# tjj Backlog

This is the canonical `tjj` punchlist.

## Current Priority

1. Rebase the workflow onto native `jj` primitives before further Rust-polish work.
   - Spec gate: before implementation, enumerate the exact spec requirements this item touches; after implementation, explicitly verify full spec compliance and call out any remaining gaps.
   - Test gate: add or extend automated coverage that exercises the touched spec contract, not just happy-path command output.
   - Audit each custom runtime/state concept against existing `jj` commands and metadata.
   - Prefer wrapping native `jj` change, workspace, bookmark, and recovery primitives over custom state.
   - See `docs/jj-native-first.md`.
   - Broad full-surface audit is now captured in `docs/jj-surface-audit.md`.
   - `do` / `try` / `done` deep dive is captured in `docs/jj-do-try-audit.md`.
   - Preserve the spec as fixed; classify each requirement as native `jj`, thin wrapper, or irreducible `tjj` state before rewriting implementation.
   - Implementation should start with `do` / `try` / `done`, then workspace/change binding, because those look like the highest-overlap custom-VCS areas.
   - Keep the product model task-first:
     - `jj` workspaces are substrate
     - `tjj` tasks are the user-facing execution primitive
     - `task start` should move toward creating or reusing a task workspace home rather than binding to an arbitrary current `jj` workspace
   - See `docs/jj-tjj-mapping.md`.

2. Tighten command/domain boundaries after the `clap` migration, but only where the structure is likely to survive the `jj`-native pass.
   - Spec gate: before implementation, enumerate the exact spec requirements this item touches; after implementation, explicitly verify full spec compliance and call out any remaining gaps.
   - Test gate: add or extend automated coverage that exercises the touched spec contract, not just happy-path command output.
   - Keep command modules thin and execution-only.
   - Push reusable behavior into domain services where it does not already live.
   - Keep renderers focused on user-facing result presentation.
   - Current gap:
     - command handlers still own too much orchestration, repo mutation, and stdout flow control
     - we are not yet at top-tier Rust CLI quality standards

3. Extend the new scripted smoke coverage as the CLI grows.
   - Spec gate: before implementation, enumerate the exact spec requirements this item touches; after implementation, explicitly verify full spec compliance and call out any remaining gaps.
   - Test gate: add or extend automated coverage that exercises the touched spec contract, not just happy-path command output.
   - Keep `scripts/smoke_cli.sh` green.
   - Add new command flows there when lifecycle behavior expands.

4. Add Rust-native integration coverage for the core CLI lifecycle.
   - Spec gate: before implementation, enumerate the exact spec requirements this item touches; after implementation, explicitly verify full spec compliance and call out any remaining gaps.
   - Test gate: add or extend automated coverage that exercises the touched spec contract, not just happy-path command output.
   - Reduce dependence on shell-only substring assertions.
   - Build toward a full spec harness, not just a regression smoke layer.
   - Cover command results, exit codes, file/runtime side effects, and spec-level invariants from Rust tests.

5. Polish the visible CLI contract.
   - Spec gate: before implementation, enumerate the exact spec requirements this item touches; after implementation, explicitly verify full spec compliance and call out any remaining gaps.
   - Test gate: add or extend automated coverage that exercises the touched spec contract, not just happy-path command output.
   - Replace provisional help text like `Rust CLI scaffold`.
   - Tighten naming, help copy, and output consistency.

6. Finish the template command surface on top of the `clap` migration.
   - Spec gate: before implementation, enumerate the exact spec requirements this item touches; after implementation, explicitly verify full spec compliance and call out any remaining gaps.
   - Test gate: add or extend automated coverage that exercises the touched spec contract, not just happy-path command output.
   - Preserve the stdout/stderr contract:
     - stdout returns machine-consumable paths
     - stderr gives human guidance
   - Keep `--open` using `VISUAL` then `EDITOR`.
   - Preserve default-template inheritance for `task create`.

7. Harden audit artifact verification and auditor integration.
   - Spec gate: before implementation, enumerate the exact spec requirements this item touches; after implementation, explicitly verify full spec compliance and call out any remaining gaps.
   - Test gate: add or extend automated coverage that exercises the touched spec contract, not just happy-path command output.
   - Keep `tjj` verifying signed artifacts only.
   - Rehearse the privileged auditor flow in a realistic repo setup.
   - Current gap:
     - `task close` verifies existing signed artifacts but does not yet invoke the auditor path itself
   - Deferred follow-on after the `jj`-native pass:
     - add a non-closing `task check` surface for acceptance evaluation before adjudication
     - it should run acceptance checks without mutating task status to `closed`
     - it likely needs flags to scope evaluation to automated checks, auditor checks, or both
     - `task close` should remain the adjudication step; `task check` should be the dry-run / preflight surface

8. Polish watcher operations and deepen testbed rehearsal.
   - Spec gate: before implementation, enumerate the exact spec requirements this item touches; after implementation, explicitly verify full spec compliance and call out any remaining gaps.
   - Test gate: add or extend automated coverage that exercises the touched spec contract, not just happy-path command output.
   - Keep restore-after-write behavior predictable.
   - Rehearse stricter enforcement in the dedicated testbed before self-hosting.

9. Add repo-local version-control discipline.
   - Spec gate: before implementation, enumerate the exact spec requirements this item touches; after implementation, explicitly verify full spec compliance and call out any remaining gaps.
   - Test gate: add or extend automated coverage that exercises the touched spec contract, not just happy-path command output.
   - Keep the `tjj` source under colocated `git` + `jj`.
   - Commit at meaningful boundaries.
   - Stop using adopter repos or symlinks as execution context for `tjj` development.

## Already Landed In Working Tree

- The CLI command contract now uses typed `clap` parsing and generated help output.
- Bespoke top-level usage text and manual flag parsing have been removed.
- Numeric task ids are plain monotonic auto-increment integers.
- Numeric try ids are plain auto-increment integers scoped to a task.
- Task files no longer encode mutable slugs in the canonical path.
- `task cancel` exists with delete-vs-archive behavior and binding cleanup.
- Default/local task-id allocation moved to `.tjj/runtime/ids/task.toml`.
- The CLI has been split away from the previous monolithic `main.rs`.
- Repeatable scripted smoke coverage now exists in `scripts/smoke_cli.sh` for:
  - `template list|show|create`
  - `task create|start|status|cancel`
  - `try`
  - `do --this`
  - `done`
  - `watch add|remove|start|status|stop`
- Rust-native integration coverage now exists for the local change model in `src/cli/tests/local_spec.rs`.
- `do` now emits a typed local retrieval packet rendered at the command edge.
- Rust-native integration coverage now exercises multi-workspace task binding against real `jj workspace` behavior.
- Rust-native integration coverage now exercises the current cross-workspace `task start` behavior,
  including old-workspace runtime cleanup.
  This is implementation coverage, not a settled product contract; the target model remains
  task-first create-or-reuse, not incidental workspace rebinding.
- `done` now records durable do checkpoints in the task file and that contract is covered in Rust tests.
- Rust-native integration coverage now exercises close/audit behavior for no-acceptance close, programmatic acceptance, audited acceptance, tampered audit rejection, and non-audited audit rejection.
- Rust-native integration coverage now exercises `task cancel` behavior for draft deletion, history-bearing archival, `--no-archive`, and runtime-binding cleanup.
- Rust-native integration coverage now exercises the template stdout/stderr contract and `VISUAL`-before-`EDITOR` behavior for `--open`.
- Rust-native integration coverage now exercises watcher invariants for unauthorized restore, matching-lease authorization, mismatched-lease denial, and session-local `--add` / `--ignore` overlays.
- Archived try catalog metadata now lives in durable task-local history instead of machine-local runtime state, while still pointing at native `jj` changes.
- The `jj` / `tjj` substrate-to-product mapping is now explicitly documented in `docs/jj-tjj-mapping.md`.
- That mapping has now been expanded into a full-surface contract, including the explicit
  non-equivalences between task/workspace/change/bookmark/op-log concepts.
- The first post-`clap` command-boundary cleanup is underway in the `task` and `local` command paths.
- A `jj`-native-first audit note now exists in `docs/jj-native-first.md`.

## Follow-On Work

- Controlled self-hosting rehearsal after watcher and audit flows are less provisional.
  This also requires an explicit pre/post spec-compliance check and automated coverage for the touched contract.
- Lightweight interactive CLI enhancements if they help real task authoring.
  This also requires an explicit pre/post spec-compliance check and automated coverage for the touched contract.
