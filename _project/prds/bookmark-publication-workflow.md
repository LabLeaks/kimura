# PRD: Bookmark And Publication Workflow

## Status

Draft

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

This PRD exists to settle that before adding bookmark/publication commands.

## Existing Constraints

Already established:
- task != bookmark
- `task close` != commit / push / land
- bookmarks are publication substrate, not the durable work record
- `jj` already owns bookmark and push mechanics

## Product Questions To Answer

1. Does every started task get a bookmark automatically, or only tasks that are explicitly being prepared for publication?
2. Is bookmark creation automatic, suggested, or explicit?
3. Is publish a separate command from close?
4. Is land a separate command from publish?
5. Is `task.jj.bookmark` a cached observation of native `jj` state, an intended policy target, or both?
6. How should remote selection work?

## Recommended Direction

### 1. Keep task close separate from publish

Recommendation:
- `task close` remains acceptance adjudication only
- close should not implicitly create bookmarks or push anything

Reason:
- this preserves the existing task-vs-publication boundary
- it avoids silently coupling acceptance with remote side effects

### 2. Make publication explicit

Recommendation:
- add a dedicated publish surface later, rather than hiding it inside `task close`

Likely shape:
- `tjj task publish <task-id>`

Reason:
- native `jj git push` is already explicit and side-effectful
- `tjj` should preserve that explicitness while wrapping policy

### 3. Treat bookmarks as optional until publication is intended

Recommendation:
- do not require every active task to own a bookmark from the moment it starts
- create or assign a bookmark when the task is ready to enter a publication workflow

Reason:
- task execution and publication are different lifecycle stages
- not every task will necessarily become a publishable branch-like unit immediately

### 4. Use repo-configured prefix for default naming, but keep explicit override possible

Recommendation:
- if `tjj` creates a bookmark automatically for publish, default to `<bookmark_prefix><task-id>`
- allow explicit override when needed

Reason:
- this is simple
- it aligns with task identity without confusing bookmark identity with task identity

## Proposed Minimal Contract

If the recommendations above are accepted, the minimal initial contract would be:

- `task start` does not create a bookmark
- `task close` does not publish
- a later explicit publish command may create or update a bookmark
- default bookmark naming uses configured prefix plus task id
- task metadata records the chosen bookmark name once one exists

## Non-Goals

This slice should not:
- replace native `jj` bookmark/push mechanics
- make bookmarks into canonical task identity
- hide remote side effects behind close
- define a full merge/land automation flow before basic publish semantics exist

## Dependencies

- `_project/SPEC.md`
- `_project/research/bookmark-publication-audit.md`
- native `jj` bookmark and `jj git push` behavior
