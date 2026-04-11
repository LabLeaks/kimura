# PRD: Bookmark And Publication Workflow

## Status

Accepted

## Why This Exists

The repo already assumes publication matters:
- product language talks about close/land semantics
- task schema has `jj.bookmark`
- init scaffolds a bookmark prefix

But there is no settled contract for:
- when a task gets a bookmark
- whether publish is separate from close
- whether land is separate from publish
- how much of this `tjj` should wrap versus delegating directly to `jj`

This PRD exists to settle the boundary before adding accidental scope.

## Existing Constraints

Already established:
- task != bookmark
- `task close` != commit / push / land
- bookmarks are publication substrate, not the durable work record
- `jj` already owns bookmark and push mechanics
- remote state is a `jj`/Git concern, not a `tjj` concern

## Locked Decisions

### 1. `tjj` does not own bookmarks

Decision:
- bookmarks remain native `jj` substrate
- `tjj` does not make bookmarks a first-class workflow primitive

Implication:
- users may use `jj bookmark` directly when they want bookmarks
- `tjj` should not require bookmarks for ordinary task execution

### 2. `tjj` does not own publish/fetch/push/remote behavior

Decision:
- publication is a pure `jj`/Git concern
- `tjj` does not wrap push, fetch, remote selection, or remote tracking

Implication:
- there should be no `tjj task publish` command in the current product model
- there should be no `tjj` remote-management surface

### 3. `task close` stays unrelated to bookmark/remote state

Decision:
- `task close` remains acceptance/audit adjudication only
- close does not imply bookmark creation, push, publish, or land

### 4. `land` is out of scope for `tjj`

Decision:
- landing/integration remains a repo/VCS concern outside `tjj`

Implication:
- `tjj` should not define or wrap a generic land command
- repo-specific landing policy belongs in native `jj`/Git workflows or repo policy outside `tjj`

### 5. Existing bookmark metadata is provisional, not a commitment

Decision:
- `task.jj.bookmark` and `bookmark_prefix` should be treated as provisional metadata/config, not as a committed product surface

Implication:
- they may be removed or de-emphasized unless a concrete local graph-hygiene use case appears

## Product Contract

The resulting contract is:

- `task start` does not create bookmarks
- `task close` does not publish
- `tjj` does not define a publish command
- `tjj` does not define a land command
- bookmarks, remotes, and push/fetch remain native `jj`/Git concerns
- if bookmark-related metadata remains in repo config or task schema, it is not a first-class workflow commitment

## Non-Goals

This slice should not:
- replace native `jj` bookmark/push mechanics
- make bookmarks into canonical task identity
- add a `tjj` publish surface
- add a `tjj` land surface
- hide remote side effects behind close

## Follow-On Cleanup

Recommended next cleanup:
- remove or de-emphasize bookmark-specific config/schema fields unless a concrete local-only use case appears
- keep the spec and mapping docs explicit that bookmarks are out-of-scope substrate

## Parking Lot

One narrow future-facing exception may still fit the boundary:

- `tjj` could potentially help prepare a clean local publishable line from a selected set of tasks
- example shape: `tjj publish --tasks 1,2,3,4`

Strict boundary if that ever happens:
- `tjj` would only manage local graph hygiene
- `tjj` could potentially assemble/squash/merge selected task work into one clean local line
- `tjj` could optionally assign a local bookmark as part of that local graph-prep step
- actual remote push/fetch/remotes would still stay entirely in native `jj`/Git

This is intentionally parked, not current scope.
