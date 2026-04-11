# AGENTS

## Repo Scope

- Treat this repository as the only source of truth for `tjj`.
- Do not work through adopter-repo symlinks or plugin mounts.

## Tooling

- Use the repo's declared tool manager.
- For Rust commands, prefer `mise exec rust@stable -- cargo ...`.
- Prefer `rg` for search.
- Prefer `jj` for local VCS inspection and checkpoints in this repo.
- Keep Git compatibility, but do not default back to Git for ordinary local workflow unless a task specifically requires it.

## Documentation Workflow

- Treat `_project/` as the canonical home for living project docs:
  - `_project/PRODUCT.md`
  - `_project/SPEC.md`
  - `_project/BACKLOG.md`
  - `_project/adrs/`
  - `_project/prds/`
  - `_project/sprints/`
  - `_project/research/`
- Keep permanent product truth out of session handoff docs.
- Use session handoff docs only for temporary session context, open loops, and transfer notes that have not yet been digested into `_project/`.
- When product direction, architecture, or process changes, update the relevant `_project/` docs in the same slice.
- Keep `docs/` for supporting design/reference material, implementation notes, and detailed audits.

## Engineering Workflow

- Before implementing, identify the exact spec surface being changed.
- After implementing, explicitly verify the touched behavior against the spec and call out any remaining gaps.
- Build toward full behavioral spec coverage in automated tests, not just spot coverage for recent changes.
- Add or extend automated coverage for the touched contract; do not rely only on happy-path manual smoke checks.
- Prefer tests written against the behavioral contract and externally visible outcomes rather than implementation details.
- Only couple tests to implementation details in rare cases where an implementation quirk is itself the behavior that must be locked down.
- Before treating work as accepted, run at least `cargo check`, update docs if needed, and checkpoint in VCS.
- When checkpointing locally, prefer `jj` operations unless the work specifically needs a Git commit or Git-only integration step.

## Code Style And Rules

- Keep command parsing/validation separate from domain logic.
- Keep result rendering focused on user-facing outcomes, not bespoke argument plumbing.
- Keep output and side-effect orchestration at the edge; do not spread presentation logic through workflow code.
- Prefer small, composable domain helpers over monolithic command handlers.
