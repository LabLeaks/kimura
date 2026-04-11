# AGENTS

## Repo Scope

- Treat this repository as the only source of truth for `tjj`.
- Do not work through adopter-repo symlinks or plugin mounts.
- `oneintegration` is not execution context for this repo.

## Tooling

- Use the repo's declared tool manager.
- For Rust commands, prefer `mise exec rust@stable -- cargo ...`.
- Prefer `rg` for search.
- Prefer `jj` for local VCS inspection and checkpoints in this repo.
- Treat moving day-to-day repo workflow onto `jj` as active direction even before `tjj` is ready to self-host.
- Keep Git compatibility, but do not default back to Git for ordinary local workflow unless a task specifically requires it.

## Process

- Keep docs current when product or architecture direction changes.
- Keep `docs/backlog.md` current as the canonical punchlist.
- Keep `docs/session-handoff-2026-04-10.md` current until it is superseded by a newer handoff.
- Before treating work as accepted, run at least `cargo check`, update docs if needed, and checkpoint in VCS.
- When checkpointing in VCS locally, prefer `jj` operations unless the work specifically needs a Git commit or Git-only integration step.

## Current Direction

- Prefer thin wrappers on native `jj` primitives over custom VCS-like state whenever possible.
- Re-evaluate existing custom runtime/state layers before polishing Rust structure that may disappear in a `jj`-native redesign.
- The `clap` migration is landed; do not reintroduce hand-rolled CLI parsing.
- Keep domain logic separate from command parsing.
- Keep result rendering focused on user-facing outcomes, not bespoke argument plumbing.
- Move the repo's operational workflow toward `jj` as the default local interface ahead of `tjj` self-hosting.
