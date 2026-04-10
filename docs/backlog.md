# tjj Backlog

This is the canonical `tjj` punchlist.

## Current Priority

1. Tighten command/domain boundaries after the `clap` migration.
   - Keep command modules thin and execution-only.
   - Push reusable behavior into domain services where it does not already live.
   - Keep renderers focused on user-facing result presentation.
   - Current gap:
     - command handlers still own too much orchestration, repo mutation, and stdout flow control
     - we are not yet at top-tier Rust CLI quality standards

2. Extend the new scripted smoke coverage as the CLI grows.
   - Keep `scripts/smoke_cli.sh` green.
   - Add new command flows there when lifecycle behavior expands.

3. Add Rust-native integration coverage for the core CLI lifecycle.
   - Reduce dependence on shell-only substring assertions.
   - Cover command results, exit codes, and file/runtime side effects from Rust tests.

4. Polish the visible CLI contract.
   - Replace provisional help text like `Rust CLI scaffold`.
   - Tighten naming, help copy, and output consistency.

5. Finish the template command surface on top of the `clap` migration.
   - Preserve the stdout/stderr contract:
     - stdout returns machine-consumable paths
     - stderr gives human guidance
   - Keep `--open` using `VISUAL` then `EDITOR`.
   - Preserve default-template inheritance for `task create`.

6. Harden audit artifact verification and auditor integration.
   - Keep `tjj` verifying signed artifacts only.
   - Rehearse the privileged auditor flow in a realistic repo setup.

7. Polish watcher operations and deepen testbed rehearsal.
   - Keep restore-after-write behavior predictable.
   - Rehearse stricter enforcement in the dedicated testbed before self-hosting.

8. Add repo-local version-control discipline.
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
- The first post-`clap` command-boundary cleanup is underway in the `task` and `local` command paths.

## Follow-On Work

- Controlled self-hosting rehearsal after watcher and audit flows are less provisional.
- Lightweight interactive CLI enhancements if they help real task authoring.
