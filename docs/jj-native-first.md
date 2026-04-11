# `jj`-Native First

The implementation goal for `tjj` is not to build a parallel VCS.

Where `jj` already has a native primitive, `tjj` should prefer to wrap, constrain, and explain that
primitive instead of inventing long-lived custom state.

This rule applies to the full `tjj` surface, not only `do` / `try` / `done`.
The broad classification now lives in `docs/jj-surface-audit.md`, and the local change-layer deep
dive lives in `docs/jj-do-try-audit.md`.

## Rule

Prefer thin wrappers on `jj` for:
- change creation and movement
- workspace management
- bookmark-based Git interop
- recovery and rollback
- status/diff/restore inspection

Only add durable `tjj` state when the concept is clearly outside `jj` itself, for example:
- task intent and acceptance contracts
- repo-local workflow policy
- privileged review artifacts
- retrieval/context packets
- archived try identity when the spec requires task-scoped try ids

The standard is not "similar enough to `jj`".
The standard is "preserve the `tjj` spec while deleting redundant VCS-like scaffolding".

## Current Suspect Reinvention

### 1. `do` / `try` / `done`

Current implementation:
- runtime local state under `.tjj/runtime/local/`
- archived try metadata in task-local durable metadata
- archived tries are now indexed to native `jj` changes, but the surrounding runtime model is still custom

Why this is suspicious:
- `jj` already has native change creation, edit movement, and recovery operations
- likely relevant primitives:
  - `jj new`
  - `jj squash`
  - `jj split`
  - `jj abandon`
  - `jj undo`
  - `jj op log`
  - `jj op restore`

Desired direction:
- redefine `do` / `try` as thin policy wrappers over native `jj` change operations
- remove custom patch archival if native `jj` history/edit operations can represent the same workflow more directly

### 2. Workspace binding

Current implementation:
- workspace/task binding recorded under `.tjj/workspaces/<workspace>.toml`

Why this is suspicious:
- `jj` already has native workspace concepts and commands
- `tjj` may still need task metadata, but should not ignore existing workspace identity and lineage
- more importantly, `tjj` should stay task-first instead of exposing workspace identity as a co-equal
  product concept

Desired direction:
- use `jj workspace` semantics as hidden substrate behind task execution
- keep `tjj` metadata limited to task-level policy and intent
- move toward `task start` creating or reusing the task's workspace home rather than binding to
  whatever underlying workspace the operator happened to be standing in

### 3. Recovery model

Current implementation:
- watcher restore plus custom local runtime cleanup

Why this is suspicious:
- `jj` already provides strong operation-log-based recovery

Desired direction:
- surface `jj undo`, `jj op log`, and `jj op restore` more directly in product and operator guidance
- avoid building bespoke recovery semantics when `jj` already owns the source of truth

### 4. Bookmark usage

Current implementation:
- bookmark is a field in task metadata, but not yet a strong first-class interop primitive

Desired direction:
- lean on native `jj` bookmarks for Git-facing publication and tracking where appropriate
- avoid custom mapping layers unless they add clear product value

## Implementation Order

1. Audit each custom runtime/state concept against existing `jj` commands and metadata.
2. Classify each concept as:
   - keep as `tjj`-native product state
   - wrap a `jj` primitive
   - remove as redundant
3. Audit the full `tjj` surface against that rule before making large structural cleanups.
4. Rework `do` / `try` first, since it appears to have the highest custom-VCS surface area.
5. Rework workspace/change binding and bookmark/publication flow next.
6. Only then continue Rust-structure cleanup that would survive the `jj`-native simplification.
