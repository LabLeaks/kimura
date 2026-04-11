# `do` / `try` / `done` vs Native `jj`

This note narrows the broader `jj`-native-first direction to the current highest-overlap area:
the local change layer.

Current implementation lives mostly in:
- `src/cli/src/local.rs`
- `src/cli/src/commands/local.rs`

## Current Custom Mechanisms

Today `tjj` models local execution with custom state and patch archival:
- active local state under `.tjj/runtime/local/<workspace>.toml`
- archived try metadata under `.tjj/runtime/tries/<task>/<try>.toml`
- archived try patch files under `.tjj/runtime/tries/<task>/<try>.patch`
- try replay via `git apply`
- try switching by:
  - diffing from a stored origin commit
  - writing a patch file
  - restoring paths to the origin
  - reapplying a stored patch

That is operationally workable, but it is also the clearest place where `tjj` is behaving like a
mini VCS on top of `jj`.

## Native `jj` Primitives That Matter

From local `jj --help`:

### `jj new`

`jj new`:
- creates a new empty change
- by default edits it in the working copy
- can create a new change on top of `@` or other revisions

Relevant fit:
- this is the most obvious primitive for "start a fresh local lane"

### `jj squash`

`jj squash`:
- moves changes from one revision into another
- defaults to moving from the working-copy revision
- can abandon the emptied source revision automatically

Relevant fit:
- this is the strongest candidate for "promote this speculative work into the main line"

### `jj split`

`jj split`:
- splits a revision into two
- can create parent/child or parallel commits
- can extract selected changes into a new commit

Relevant fit:
- this may be useful for turning a single mixed working change into "keep this as do" vs "branch this as try"

### `jj undo` / `jj op restore`

`jj undo`:
- undoes the last operation

`jj op restore`:
- restores repo state to an earlier operation by creating a new operation

Relevant fit:
- this is native recovery machinery and should be preferred over bespoke "recover custom runtime state" logic wherever possible

### `jj workspace add`

`jj workspace add`:
- creates a new workspace
- can place its working-copy commit on top of selected parent revisions

Relevant fit:
- if `try` or parallel task execution really wants separate working copies, this is the native primitive

## Likely Mapping

This is the current best-fit direction, not yet the final contract.

### `do`

Desired meaning:
- the active linear local lane for the task

Likely `jj` shape:
- the current working-copy change `@`
- optionally created/reset with `jj new`

Implication:
- `do` should probably not need much durable custom state beyond task/lease policy and maybe an explicit mode marker if UX still benefits from it

### `try`

Desired meaning:
- a speculative alternative from a shared origin

Likely `jj` shape:
- one or more sibling/child changes created with native `jj` operations rather than patch files
- candidate primitives:
  - `jj new`
  - `jj split`
  - possibly separate workspaces via `jj workspace add` when the user actually wants parallel working copies

Implication:
- archived try metadata plus `.patch` replay is the first thing to challenge

### `do --this`

Desired meaning:
- take the currently active speculative lane and make it the main local lane

Likely `jj` shape:
- either:
  - the "main lane" is just the working-copy change already, in which case this becomes mostly metadata/policy cleanup
  - or promotion is modeled by moving changes with `jj squash` and abandoning the now-empty speculative source

Implication:
- this should become a thin wrapper on `jj` commit/change movement, not patch promotion

### `do --try <id>`

Desired meaning:
- revive a previously parked speculative lane and make it the main local lane

Likely `jj` shape:
- revive/select an existing `jj` change rather than replaying a stored patch
- if resurrection needs custom metadata at all, it should identify a native `jj` change, not a patch file

Implication:
- the current archive format is probably the wrong abstraction boundary

### `done`

Desired meaning:
- close the active linear local lane

Likely `jj` shape:
- mostly lease/runtime cleanup
- possibly no VCS mutation at all unless we want an explicit `jj new` to leave a clean empty working-copy change

Implication:
- `done` may remain largely `tjj`-specific, but it should operate over native `jj` state rather than custom try artifacts

## Preliminary Conclusions

1. `do` / `try` is the highest custom-VCS surface area in the project.
2. Patch archival and `git apply` replay are the first things that should be treated as provisional scaffolding.
3. The next real implementation step should be a prototype design that uses native `jj` changes as the try identity instead of patch files.
4. Until that design lands, further deep cleanup in `local.rs` should be conservative.

## Recommended Next Step

Build a concrete prototype for one narrowed question:

"Can `try` be represented as native `jj` changes, with promotion implemented by `jj` change movement,
without relying on `.patch` archives at all?"

If yes:
- redesign the local state model around native change ids
- delete the patch archive path

If no:
- document exactly which missing `jj` behavior forces the custom layer to remain
