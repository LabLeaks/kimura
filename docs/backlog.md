# tjj Backlog

This is the canonical `tjj` punchlist.

## Current Priority

1. Replace the hand-rolled CLI contract with `clap`.
   - Define the full command tree in typed `clap` structs/enums.
   - Delete bespoke usage text and manual flag parsing.
   - Let `clap` own validation, defaults, and help output.

2. Finish the template command surface on top of the `clap` migration.
   - Preserve the stdout/stderr contract:
     - stdout returns machine-consumable paths
     - stderr gives human guidance
   - Keep `--open` using `VISUAL` then `EDITOR`.
   - Preserve default-template inheritance for `task create`.

3. Tighten command/domain boundaries.
   - Keep command modules thin.
   - Keep task/watch/local behavior in domain services.
   - Keep rendering focused on result presentation, not argument plumbing.

4. Verify the current task lifecycle with targeted smoke tests.
   - `task create`
   - `task start`
   - `task cancel`
   - `do` / `try` / `done`
   - `template list|show|create`

5. Add repo-local version-control discipline.
   - Keep the `tjj` source under colocated `git` + `jj`.
   - Commit at meaningful boundaries.
   - Stop using adopter repos or symlinks as execution context for `tjj` development.

## Already Landed In Working Tree

- Numeric task ids are plain monotonic auto-increment integers.
- Numeric try ids are plain auto-increment integers scoped to a task.
- Task files no longer encode mutable slugs in the canonical path.
- `task cancel` exists with delete-vs-archive behavior and binding cleanup.
- Default/local task-id allocation moved to `.tjj/runtime/ids/task.toml`.
- The CLI has been split away from the previous monolithic `main.rs`.

## Follow-On Work

- Audit artifact verification and auditor integration hardening.
- Watcher operational polish and testbed rehearsal depth.
- Lightweight interactive CLI enhancements if they help real task authoring.
