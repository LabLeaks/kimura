# Session Handoff 2026-04-10

This file is temporary session context only.

Canonical living project truth now belongs in:
- `../_project/PRODUCT.md`
- `../_project/SPEC.md`
- `../_project/BACKLOG.md`

If content here becomes durable product/process truth, digest it into `_project/` rather than extending this file indefinitely.

## Reset Note

This repository is now the source of truth for `tjj`.

Do not resume work through an adopter repo, symlink, or plugin mount.
The previous session mixed external execution contexts into this tree. That coupling caused
version-control confusion and should not be used going forward.

## Verified State

As of this handoff:
- the Rust CLI passes `cargo check`
- the `tjj` tree has been refactored away from the previous giant `main.rs`
- command logic now lives under `src/cli/src/commands/`
- rendering now lives under `src/cli/src/render/`
- `main.rs` is just the entrypoint
- command parsing/help/validation now lives in `clap`
- manual smoke coverage has been rerun for task/local/template/watch flows from a fresh temp repo
- repeatable scripted smoke coverage now exists at `scripts/smoke_cli.sh`
- Rust-native integration coverage now exists for the local change model in `src/cli/tests/local_spec.rs`
- `do` now emits a local retrieval packet in addition to local-state status
- multi-workspace task binding is now covered against real `jj workspace` behavior
- the current cross-workspace `task start` implementation clears old workspace/runtime state so one
  task is active in one workspace at a time
- `task start` now reuses an existing task home instead of rebinding to the caller's current raw
  workspace, and starting an unbound task from a non-home raw workspace now creates a dedicated
  task home
- `done` now records durable do checkpoints in task metadata and that contract is covered in Rust tests
- close/audit behavior is now covered in Rust tests for no-acceptance close, programmatic acceptance, audited acceptance, tampered audit rejection, and non-audited audit rejection
- `task cancel` behavior is now covered in Rust tests for draft deletion, history-bearing archival, `--no-archive`, and runtime-binding cleanup
- template stdout/stderr contract and `VISUAL`-before-`EDITOR` behavior are now covered in Rust tests
- watcher invariants are now covered in Rust tests for unauthorized restore, matching-lease authorization, mismatched-lease denial, and session-local overlay behavior
- archived try catalog metadata now lives in durable task-local history instead of machine-local runtime state, while still pointing at native `jj` changes
- the product-language mapping between `jj` substrate and `tjj` primitives is now captured in `docs/jj-tjj-mapping.md`
- that mapping has now been expanded into a full-surface contract, including explicit "do not confuse" rules for task vs workspace/change/bookmark/op-log concepts
- a `jj`-native-first audit note now exists at `docs/jj-native-first.md`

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
  - close contract
  - `jj` binding
- Task ids are plain monotonic integers.
- Titles are part of the immutable task contract, not identity.
- Slugs are not part of canonical task identity or task file paths.
- Creating a task inside a workspace with an active task should infer that active task as the parent unless explicitly overridden.
- Task decomposition is a graph and can nest indefinitely.

### Workspace / change model

- In `tjj` terms, the task is the execution primitive; users should think in tasks, not workspaces.
- Under the hood, an active task maps to one primary `jj` change and one underlying workspace home.
- `jj` workspaces may exist in parallel as substrate, but they are not meant to be co-equal user-facing `tjj` objects.
- Multiple agents may share one task/workspace home only when they are intentionally collaborating on the same task.
- Child-task workspace mechanics are substrate; the user-facing structure is the task graph, not a workspace graph.
- Current implementation gap:
  - `task start` now reuses existing homes and creates dedicated homes when launched from non-home raw workspaces
  - the remaining open question is whether starting an unbound task from the canonical root/default workspace should remain a valid initial home or move to a dedicated managed-home model for every task
- Current coverage note:
  - existing-home reuse is now covered in Rust tests
  - non-home start creating a dedicated task home is now covered in Rust tests

### Local change model

- The local execution layer is:
  - `do`
  - `try`
  - `done`
- This local layer supersedes the old checkpoint idea.
- `do` is the active linear local change.
- `try` is speculative work from a shared origin.
- `done` closes the active `do`.
- `done` records a durable checkpoint entry in task-local history; it does not close the task.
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
- Current implementation gap:
  - `task close` verifies existing signed artifacts, but it does not yet invoke the auditor path itself
- Planned command surface addition:
  - add `task check` as a non-closing acceptance preflight
  - it should be able to run automated checks, auditor checks, or both without closing the task
  - this is explicitly deferred until after the `jj`-native pass; it is not a current blocker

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

- The CLI command tree should live in typed `clap` structs/enums.
- `clap` owns parsing, defaults, validation, and generated help output.
- Do not reintroduce bespoke flag parsing or handwritten usage plumbing.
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

3. `clap` migration landed
   - the full command tree now parses through typed `clap` structs/enums
   - handwritten top-level usage output was removed
   - command modules now execute typed arguments instead of parsing raw argv slices

4. Smoke verification rerun
   - verified from a fresh temp repo:
     - `init --vcs jj`
     - `template list|create|show`
     - `task create|start|status|cancel`
     - `try`
     - `do --this`
     - `done`
     - `watch add|remove|start|status|stop`

5. Scripted smoke harness added
   - `scripts/smoke_cli.sh` now builds the Rust CLI and replays the temp-repo smoke flow end to end

## Deprecated / Dropped Paths

- Do not revive the idea that `tjj` should be developed through `oneintegration/plugins/tjj`.
- Do not reintroduce slug-based task identity.
- Do not reintroduce a separate checkpoint primitive alongside `do` / `try` / `done`.
- Do not make hooks the primary enforcement mechanism; hooks are reminder/bootstrap helpers plus auditor integration.
- Do not add a standalone bypass feature inside `tjj`; watcher off is the explicit escape hatch.
- Do not rename `audited` acceptance to `semantic audit`.
- Do not assume every task must have audited or programmatic acceptance.

## Bodies Buried / Risks / Incompleteness

- The command split is real, but some domain boundaries are still thinner in intent than in implementation.
- Some current runtime/state layers may be standing in for native `jj` primitives and should be audited before further structural polish.
- Scripted smoke coverage exists for the core lifecycle, but it is still a shell harness rather than integrated Rust tests.
- Docs were partially stale around the old plugin/symlink development shape and have now been corrected, but future sessions should continue checking for drift.
- The repo was initialized late, so the current initial commit is a single large baseline snapshot rather than a clean sequence of historical commits.
- `jj` is initialized, but user identity is not yet configured for future `jj` commits.
- I removed the old `oneintegration/plugins/tjj` symlink so future work should happen directly in this repo.
- The current code compiles and the core CLI flow was manually smoked, but repeatable integration coverage still needs to be written.

## Recommended Immediate Next Step

1. Use `docs/jj-surface-audit.md` as the broad spec-vs-`jj` map for the whole product surface.
2. Rework the highest-overlap areas into thin `jj` wrappers before doing more Rust-structure polish, starting with `do` / `try` / `done`.
3. Audit workspace/task binding and bookmark/publication flow next against native `jj` semantics,
   using `docs/jj-tjj-mapping.md` to avoid repeating substrate/product confusion.
4. Extend `scripts/smoke_cli.sh` as new lifecycle behavior lands.
5. Harden audit artifact flow and privileged-auditor rehearsal.
6. Keep polishing watcher behavior in the testbed before leaning on it for self-hosting.

## Important Repo Hygiene

- Use this repository directly.
- Keep commits frequent and scoped.
- Do not rely on adopter-repo symlinks for `tjj` development.
- Keep this handoff current until it is replaced by a newer dated handoff.
