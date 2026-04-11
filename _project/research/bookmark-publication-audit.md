# Bookmark And Publication Audit

## Purpose

This note audits the `tjj` bookmark/publication surface against native `jj` behavior.

The goal is the same as the rest of the `jj`-native pass:
- preserve the `tjj` product contract
- avoid inventing a parallel VCS layer where `jj` already has the primitive

Current decision status:
- bookmarks and all remote concerns stay in native `jj`/Git
- `tjj` does not wrap publish/land/push/fetch/remotes

## Current `tjj` Surface

Current state in the repo:
- task schema has `task.jj.bookmark`
- init scaffolds `[jj].bookmark_prefix = "task/"`
- runtime config loading now parses `bookmark_prefix`
- close/land language exists in product docs
- there is no real bookmark lifecycle command surface in the CLI
- there is no publication command surface in the CLI
- no current workflow command consumes `bookmark_prefix`

Concrete code facts:
- `src/cli/src/model.rs` includes `TaskFile.jj.bookmark`
- `src/cli/src/init.rs` writes `[jj].bookmark_prefix = "task/"`
- `src/cli/src/config.rs` now parses `[jj].bookmark_prefix`
- no command module currently manages bookmarks or publication

So today the bookmark/publication model is mostly aspirational metadata, not a real workflow.

## Native `jj` Substrate

Current native substrate reviewed:
- `jj bookmark --help`
- `jj git push --help`
- official bookmarks docs: <https://docs.jj-vcs.dev/latest/bookmarks/>

Relevant native capabilities:
- local bookmark creation/update/move/rename/delete
- tracking remote bookmarks
- push safety checks
- explicit remote selection
- push by bookmark, revision, generated change-id bookmark, or named bookmark

Important native facts:
- bookmark identity is not task identity
- remote publishing is already mediated by `jj git push`
- `jj` can generate bookmark names from change ids during push, but `tjj` may still want a task-derived naming policy

## Boundary Classification

### Native `jj`

- local bookmark storage and movement
- remote bookmark tracking
- Git push/fetch publication substrate
- push safety checks

### Thin `tjj` wrapper

- none currently accepted for bookmark/remote workflows

### Must remain `tjj` state

- nothing mandatory in the current product model

## Current Product Constraints

Constraints already established elsewhere:
- task != bookmark
- `task close` != commit / push / land
- bookmarks are publication substrate, not the durable work record

That means:
- `tjj` should not treat bookmark creation as task identity
- `tjj` should not collapse close/publish/land into one hidden step
- task closure and publication need an explicit relationship rather than accidental coupling

## Current Gaps

### 1. Config-to-workflow gap

`init` writes `bookmark_prefix`, and runtime config loading now parses it, but no bookmark workflow
currently consumes it.

That means:
- repo owners can configure a naming prefix
- the setting is preserved at runtime
- but there is still no task/bookmark behavior using that policy

### 2. Cleanup gap

The repo still contains bookmark-related schema/config hints even though bookmark/remote behavior is
out of scope for `tjj`.

### 3. Contract gap

This gap is now resolved at the product-boundary level:
- `tjj` does not own bookmarks
- `tjj` does not own remotes/publication/landing
- `task close` remains unrelated to bookmark/remote state

## Recommended Next Work

1. Remove or de-emphasize bookmark-specific schema/config fields unless a concrete local-only use case appears.
2. Keep mapping/spec docs explicit that bookmarks remain out-of-scope substrate.
3. Do not add a `tjj` publish or land command.

Parking-lot exception worth remembering:
- a future helper after rollup could still fit if it only prepares a clean local line for publication
- that still must stop short of remote push/fetch concerns

Important distinction:
- task rollup is now the preferred local task-integration concept
- any future publish helper would be separate and later, not a replacement for rollup

## Bottom Line

The current system does not yet have a real bookmark/publication workflow.

It has:
- a schema field
- an init-time config field
- product language that assumes publication matters

It does not yet have:
- any accepted need for a bookmark/publication CLI surface

So the next correct move is cleanup, not new wrapper commands.
