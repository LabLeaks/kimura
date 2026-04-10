# Session Handoff 2026-04-10

## Reset Note

This repository is now the source of truth for `tjj`.

Do not resume work through an adopter repo, symlink, or plugin mount.
The previous session mixed `oneintegration` and `tjj` context because `oneintegration/plugins/tjj`
pointed at this tree. That coupling caused version-control confusion and should not be used going
forward.

## Verified State

As of this handoff:
- the Rust CLI passes `cargo check`
- the `tjj` tree has been refactored away from the previous giant `main.rs`
- command logic now lives under `src/cli/src/commands/`
- rendering now lives under `src/cli/src/render/`
- `main.rs` is just the entrypoint

Verification command:

```bash
mise exec rust@stable -- cargo check --manifest-path src/cli/Cargo.toml --target-dir /tmp/tjj-cli-target
```

## Product / Architecture Decisions Locked

- `tjj` is the workflow engine.
- `tjj-codex` is the Codex-specific integration layer.
- The primary enforcement model is watcher-based restore, not purely hook-based denial.
- Audited acceptance remains optional per task, not universal.
- Tasks can close with:
  - no acceptance
  - programmatic only
  - audited only
  - mixed acceptance
- Task ids are plain monotonic integers.
- Try ids are plain integers scoped to a task.
- Titles are mutable display text, not identity.
- `task cancel`:
  - hard deletes draft/no-history tasks by default
  - archives started/history-bearing tasks by default
  - supports `--no-archive`
- `task create` should inherit the default template automatically when present.
- `template` commands must keep stdout machine-clean and push guidance to stderr.

## What Changed In The Last Session

1. Structural refactor
   - `main.rs` was reduced to a thin entrypoint.
   - new command modules were introduced:
     - `commands/init.rs`
     - `commands/local.rs`
     - `commands/task.rs`
     - `commands/template.rs`
     - `commands/watch.rs`
   - new render modules were introduced:
     - `render/task.rs`
     - `render/local.rs`
     - `render/watch.rs`
     - `render/errors.rs`

2. Template work in progress
   - template directory/default-template config exists
   - `template list|show|create` command path exists
   - `task create` applies the default template first, then an explicit template overlay
   - `--open` uses `VISUAL` then `EDITOR`

3. Quality correction agreed but not yet executed
   - the next major refactor should move command parsing/help/validation to `clap`
   - we should not continue investing in hand-rolled CLI parsing

## Current Risks / Incompleteness

- The command split is real, but it still sits on top of bespoke parsing.
- Some renderer logic still exists only because argument/help/error handling is hand-rolled.
- Template UX needs smoke verification after the `clap` migration.
- Docs were partially stale around the old plugin/symlink development shape and have now been corrected, but future sessions should continue checking for drift.

## Recommended Immediate Next Step

1. Add `clap`.
2. Define the full `tjj` command tree there.
3. Delete custom usage/manual parsing.
4. Re-run `cargo check`.
5. Run targeted CLI smoke tests for templates and task lifecycle.
6. Commit that migration as a clean checkpoint.

## Important Repo Hygiene

- Use this repository directly.
- Keep commits frequent and scoped.
- Do not rely on adopter-repo symlinks for `tjj` development.
