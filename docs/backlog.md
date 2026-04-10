# tjj Backlog

This is the canonical `tjj` punchlist.

## Current Priority

1. Tighten command/domain boundaries after the `clap` migration.
   - Keep command modules thin and execution-only.
   - Push reusable behavior into domain services where it does not already live.
   - Keep renderers focused on user-facing result presentation.

2. Expand smoke coverage from the current manual checks into repeatable scripted checks.
   - Cover:
     - `task create`
     - `task start`
     - `task cancel`
     - `do` / `try` / `done`
     - `template list|show|create`
     - `watch add|remove|start|status|stop`

3. Finish the template command surface on top of the `clap` migration.
   - Preserve the stdout/stderr contract:
     - stdout returns machine-consumable paths
     - stderr gives human guidance
   - Keep `--open` using `VISUAL` then `EDITOR`.
   - Preserve default-template inheritance for `task create`.

4. Harden audit artifact verification and auditor integration.
   - Keep `tjj` verifying signed artifacts only.
   - Rehearse the privileged auditor flow in a realistic repo setup.

5. Polish watcher operations and deepen testbed rehearsal.
   - Keep restore-after-write behavior predictable.
   - Rehearse stricter enforcement in the dedicated testbed before self-hosting.

6. Add repo-local version-control discipline.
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
- Manual smoke checks now cover:
  - `template list|show|create`
  - `task create|start|status|cancel`
  - `try`
  - `do --this`
  - `done`
  - `watch add|remove|start|status|stop`

## Follow-On Work

- Controlled self-hosting rehearsal after watcher and audit flows are less provisional.
- Lightweight interactive CLI enhancements if they help real task authoring.
