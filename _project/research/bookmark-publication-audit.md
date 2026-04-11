# Bookmark And Publication Audit

## Purpose

This note audits the `tjj` bookmark/publication surface against native `jj` behavior.

The goal is the same as the rest of the `jj`-native pass:
- preserve the `tjj` product contract
- avoid inventing a parallel VCS layer where `jj` already has the primitive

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

- task-to-bookmark naming conventions
- choosing when a task should gain or update a bookmark
- publication UX and policy around remotes
- any task-centric wrapper command for publish/land

### Must remain `tjj` state

- whether publication is part of task closure or separate from it
- task-local record of the selected bookmark name
- any task policy about who/what may publish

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

### 2. Command-surface gap

There is no CLI surface for:
- assigning a bookmark to a task
- syncing task bookmark state from native `jj`
- publishing a task via native `jj git push`
- distinguishing task close from publish/land

### 3. Contract gap

The current product docs say close/land semantics matter, but they do not yet define:
- whether land is manual, assisted, or wrapped by `tjj`
- whether every started task should have a bookmark
- when the bookmark is created
- whether bookmark naming is mandatory or optional
- how remote selection should work

## Recommended Next Decisions

Before implementation, lock down these product questions:

1. Does every active task get a bookmark, or only tasks that are being prepared for publication?
2. Is bookmark creation automatic, suggested, or explicit?
3. Is publish a separate command from close?
4. Is land a separate command from publish?
5. Is the task file's `jj.bookmark` field canonical intent, cached observation, or both?
6. Should `bookmark_prefix` remain repo config, and if so, what exact naming contract does it control?

## Recommended Implementation Order

1. Decide the product contract in `_project/SPEC.md`.
2. Add a small native wrapper layer around:
   - `jj bookmark set|move|rename|delete|list`
   - `jj git push`
3. Add behavioral tests around task/bookmark/publication outcomes rather than raw command implementation details.

## Bottom Line

The current system does not yet have a real bookmark/publication workflow.

It has:
- a schema field
- an init-time config field
- product language that assumes publication matters

It does not yet have:
- a settled task/bookmark contract
- a CLI surface
- a tested behavioral publication model

So the next correct move is contract clarification first, then a thin wrapper on native `jj` bookmark and push primitives.
