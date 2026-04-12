# kimura Hook Model

This is supporting integration/reference material.

Canonical living product truth lives in:
- `../specs/`

`jj` gives change/workspace structure, but it does not enforce:
- active task presence
- task-aware agent execution

That enforcement now belongs primarily to `kimura watch`, not Codex hooks.

Current official hook events:
- `SessionStart`
- `PreToolUse`
- `PostToolUse`
- `UserPromptSubmit`
- `Stop`

Important practical limitation:
- there is no reliable generic post-edit hook for non-Bash edits today
- `PreToolUse` and `PostToolUse` are mainly useful for Bash interception

So hooks are best treated as optional bootstrap/reminder surfaces, not as the core rollback mechanism.

## Locked MVP rule

The MVP rule is:
- repo edits must not persist outside `kimura`

So `kimura watch` is the primary enforcement point.

At runtime, the watcher should:
1. detect whether protected repo files changed
2. detect whether a valid active task-workspace authorization window exists for the current workspace
3. if not:
   - run `jj restore <paths...>` to revert only protected repo changes immediately
   - record an enforcement event locally

Current implementation note:
- the existing repo-local stop guard demonstrates the restore logic only
- it uses `jj status` plus `.kimura.toml` enforcement scope to detect protected working-copy changes
- it uses path-targeted `jj restore <paths...>` rollback
- that logic should move under `kimura watch`

## Locked MVP signals

### Active task state

Use workspace-scoped state:
- `.kimura/workspaces/<workspace-name>.toml`

Reason:
- simple
- explicit
- supports parallel `jj` workspaces cleanly
- still allows multiple agents to share one workspace when they are intentionally working on the same active task
- avoids repo-global ambiguity about the active task

### Enforcement scope

Use repo-local config in `.kimura.toml`:
- `enforcement.protected_paths`
- `enforcement.ignored_paths`

Rules:
- protected paths are task-gated
- ignored paths are never task-gated
- if `protected_paths` is empty, enforcement is inert until the repo owner explicitly adds protected scopes
- scope matching is based on paths that actually appear in `jj status`

This lets the repo protect product, contract, and process surfaces while still allowing ordinary
`jj` flow for low-risk or machine-generated areas.

Important repo-shape note:
- symlinked external source trees are only protected at the symlink path as seen by this repo
- if the real editable source lives in another repo, that repo needs its own `kimura` enforcement too

### Restore behavior

Use path-targeted restore:
- if protected repo files changed and there is no active signed task-workspace authorization window
- run `jj restore <protected-paths...>`

This keeps the enforcement boundary honest:
- protected paths are reverted
- unprotected paths are left alone

Intentional off-road behavior is simpler:
- if you really need to edit protected repo space outside a task
- stop the watcher explicitly with `kimura watch stop`
- make the edit
- then restart enforcement with `kimura watch start`

## Optional Codex role

If a repo wants Codex-side ergonomics:
- `SessionStart` can idempotently run `kimura watch start`
- hooks can warn if no watcher is active

But the primary rollback contract does not depend on Codex firing `Stop`.
