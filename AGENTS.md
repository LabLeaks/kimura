# AGENTS

## Repo Scope

- Treat this repository as the only source of truth for `tjj`.
- Do not work through adopter-repo symlinks or plugin mounts.
- `oneintegration` is not execution context for this repo.

## Tooling

- Use the repo's declared tool manager.
- For Rust commands, prefer `mise exec rust@stable -- cargo ...`.
- Prefer `rg` for search.

## Process

- Keep docs current when product or architecture direction changes.
- Keep `docs/backlog.md` current as the canonical punchlist.
- Keep `docs/session-handoff-2026-04-10.md` current until it is superseded by a newer handoff.
- Before treating work as accepted, run at least `cargo check`, update docs if needed, and checkpoint in VCS.

## Current Direction

- Move the CLI command contract to `clap`.
- Keep domain logic separate from command parsing.
- Keep result rendering focused on user-facing outcomes, not bespoke argument plumbing.
