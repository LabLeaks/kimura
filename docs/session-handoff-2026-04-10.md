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

## Canonical Decisions Ledger

### Product split

- `tjj` is the workflow engine.
- `tjj-codex` is the Codex-specific integration layer.
- The CLI owns workflow state, lifecycle, watcher behavior, and audit artifact verification.
- The plugin owns Codex-specific bootstrap/reminder behavior and the privileged auditor flow.

### Repo / source-of-truth model

- This repository is the only source-of-truth workspace for `tjj`.
- Adopter repos are downstream consumers, not the `tjj` development workspace.
- Do not work through symlinks or plugin mounts into adopter repos.
- `tjj` itself should live in a colocated `git` + `jj` repo.

### Task model

- The task is the durable execution envelope, not just a ticket.
- Tasks carry:
  - intent
  - planned work
  - contextual refs/guidance
  - acceptance
  - `jj` binding
- Task ids are plain monotonic integers.
- Titles are mutable display text, not identity.
- Slugs are not part of canonical task identity or task file paths.
- Creating a task inside a workspace with an active task should infer that active task as the parent unless explicitly overridden.
- Task decomposition is a graph and can nest indefinitely.

### Workspace / change model

- One workspace has at most one active task at a time.
- One active task maps to one primary `jj` change in one workspace.
- Multiple workspaces may exist in parallel.
- Multiple agents may share one workspace only when they are intentionally collaborating on the same task.
- Child-task workspaces are operational siblings derived from the parent task's state, not literally nested workspaces.

### Local change model

- The local execution layer is:
  - `do`
  - `try`
  - `done`
- This local layer supersedes the old checkpoint idea.
- `do` is the active linear local change.
- `try` is speculative work from a shared origin.
- `done` closes the active `do`.
- `tjj do --this` promotes the current try into the active do.
- `tjj do --try <id>` promotes an archived try into the active do.
- When moving from one try to another, the active try is archived and the working copy is restored to the shared try origin before starting the next try.

### Watcher / enforcement model

- The primary enforcement model is watcher-based restore, not purely hook-based denial.
- `tjj watch` is the authoritative enforcement path.
- The contract is restore-after-write, not syscall-level denial.
- Unauthorized persistent repo state must not remain after watcher enforcement.
- Protected-path policy starts empty on init.
- Repo policy is edited with `tjj watch add` and `tjj watch remove`.
- `tjj watch start` can apply session-local overlays:
  - `--add`
  - `--ignore`
- There is no separate bypass concept at the `tjj` layer.
- If someone wants to work outside `tjj`, the explicit escape hatch is turning the watcher off.

### Acceptance / audit model

- Acceptance remains optional per task.
- Tasks can close with:
  - no acceptance
  - programmatic only
  - audited only
  - mixed acceptance
- Acceptance item types are exactly:
  - `programmatic`
  - `audited`
- The term is just `audited`, not `semantic audit`.
- `tjj` should verify signed audit artifacts, not trust raw secret input.
- The privileged auditor is the only path that should be able to read `.tjj-secret`.

### Cancel / lifecycle behavior

- `task cancel`:
  - hard deletes draft or no-history tasks by default
  - archives started/history-bearing tasks by default
  - supports `--no-archive`
  - clears active workspace/runtime bindings for the canceled task
- Task ids are monotonic and must not be reused.

### Templates / task authoring

- Every repo effectively has a default task template, even if minimal.
- `task create` should inherit the default template automatically when present.
- An explicit template overlays on top of the default template.
- Templates live under `.tjj/templates/`.
- `template` commands must keep stdout machine-clean and push human guidance to stderr.
- `--open` should use `VISUAL` first, then `EDITOR`.

### CLI strategy

- The current command split is an intermediate cleanup, not the final interface shape.
- The next major CLI refactor should move parsing/help/validation to `clap`.
- We should not continue investing in bespoke flag parsing or custom usage plumbing.
- Lightweight interactive enhancements are acceptable later, but there is no commitment to a full TUI.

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

## Deprecated / Dropped Paths

- Do not revive the idea that `tjj` should be developed through `oneintegration/plugins/tjj`.
- Do not reintroduce slug-based task identity.
- Do not reintroduce a separate checkpoint primitive alongside `do` / `try` / `done`.
- Do not make hooks the primary enforcement mechanism; hooks are reminder/bootstrap helpers plus auditor integration.
- Do not add a standalone bypass feature inside `tjj`; watcher off is the explicit escape hatch.
- Do not rename `audited` acceptance to `semantic audit`.
- Do not assume every task must have audited or programmatic acceptance.

## Bodies Buried / Risks / Incompleteness

- The command split is real, but it still sits on top of bespoke parsing.
- Some renderer logic still exists only because argument/help/error handling is hand-rolled.
- Template UX needs smoke verification after the `clap` migration.
- Docs were partially stale around the old plugin/symlink development shape and have now been corrected, but future sessions should continue checking for drift.
- The repo was initialized late, so the current initial commit is a single large baseline snapshot rather than a clean sequence of historical commits.
- `jj` is initialized, but user identity is not yet configured for future `jj` commits.
- I removed the old `oneintegration/plugins/tjj` symlink so future work should happen directly in this repo.
- The current code compiles, but broader end-to-end CLI smoke coverage still needs to be rerun from this standalone repo context.

## Recommended Immediate Next Step

1. Add `clap` to the Rust CLI and define the full command tree there.
2. Delete bespoke usage/manual parsing and shrink renderers that only exist to compensate for it.
3. Re-run `cargo check`.
4. Run targeted smoke tests for:
   - `task create`
   - `task start`
   - `task cancel`
   - `do` / `try` / `done`
   - `template list|show|create`
5. Update docs if the `clap` migration changes visible command shape.
6. Commit that migration as the next clean checkpoint.

## Important Repo Hygiene

- Use this repository directly.
- Keep commits frequent and scoped.
- Do not rely on adopter-repo symlinks for `tjj` development.
- Keep this handoff current until it is replaced by a newer dated handoff.
