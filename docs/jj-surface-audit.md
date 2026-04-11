# `tjj` Surface vs Native `jj`

This audit compares the full current `tjj` surface and major workflow flows against native `jj`
capabilities.

The spec remains fixed. The goal is to identify:
- what is already native `jj`
- what should become a thin wrapper on `jj`
- what must remain `tjj` product state because it is outside `jj`

This document is intentionally broader than `docs/jj-do-try-audit.md`, which dives deeply into the
local change layer.

## Inputs

Local spec sources:
- `_project/PRODUCT.md`
- `_project/SPEC.md`
- `README.md`
- `docs/architecture.md`
- `docs/change-model.md`

Current official `jj` references:
- Working copy: <https://jj-vcs.github.io/jj/latest/working-copy/>
- Bookmarks: <https://jj-vcs.github.io/jj/latest/bookmarks/>
- CLI reference: <https://jj-vcs.github.io/jj/latest/cli-reference/>

Current local `jj` command surface consulted:
- `jj new --help`
- `jj squash --help`
- `jj split --help`
- `jj undo --help`
- `jj op restore --help`
- `jj workspace --help`
- `jj workspace add --help`
- `jj bookmark --help`
- `jj status --help`
- `jj restore --help`
- `jj log --help`
- `jj git push --help`

## Classification Legend

- `native jj`
  `jj` already provides the substrate directly.
- `thin wrapper`
  `jj` provides the substrate, but `tjj` still needs workflow policy, naming, or user-facing
  coordination around it.
- `must remain tjj state`
  the concept belongs to the `tjj` product contract and is not a native `jj` concept.

## Surface Audit

### 1. Repo bootstrap: `tjj init`

What `tjj` needs:
- adopt or create a colocated `jj` repo
- keep Git compatibility
- scaffold repo-local workflow state and config

Classification:
- repo creation/adoption: `native jj`
- repo-local `tjj` config and scaffolding: `must remain tjj state`
- init UX and policy: `thin wrapper`

Why:
- `jj git init` and colocated Git/JJ operation already exist
- `.tjj.toml`, `.tjj/tasks/`, `.tjj/templates/`, watcher config, and audit config are product state

### 2. Task identity and task files

What `tjj` needs:
- task ids
- title/description/planned work/context pack
- acceptance
- parent/child graph

Classification:
- `must remain tjj state`

Why:
- `jj` does not have task envelopes, acceptance criteria, or repo-specific intent/context packs

### 3. Task-to-change/workspace binding

What `tjj` needs:
- one active task execution home at a time
- one primary `jj` change for that active task
- hidden workspace mechanics derived from the task model
- child-task workspace mechanics derived from current parent state

Classification:
- workspaces and changes themselves: `native jj`
- task binding semantics: `thin wrapper`
- active task metadata: `must remain tjj state`

Why:
- `jj workspace` already exists
- but the product primitive is the task, not the raw workspace
- `tjj` should use `jj` workspaces as substrate rather than elevating them to a co-equal user-facing concept

### 4. Task creation/start/status/show/cancel/close

#### `task create`

Classification:
- task creation: `must remain tjj state`
- inferring current parent task from workspace context: `thin wrapper`

#### `task start`

Classification:
- allocating or reusing a task's workspace/change home: `thin wrapper`

Why:
- the underlying workspace and working-copy change are native `jj`
- the task-first mapping itself is `tjj`

#### `task status` / `task show`

Classification:
- status of current change/workspace: `native jj`
- task-centric presentation and acceptance summary: `thin wrapper`
- task data itself: `must remain tjj state`

#### `task cancel`

Classification:
- abandoning or preserving changes may use `jj` primitives: `thin wrapper`
- task cancel/archive semantics and binding cleanup: `must remain tjj state`

Why:
- the spec has clear task-lifecycle rules that are not native `jj`

#### `task close`

Classification:
- `must remain tjj state`

Why:
- close is an adjudication step over acceptance and audit artifacts, not a VCS primitive

### 5. Local change layer: `do` / `try` / `done`

Classification:
- heavily mixed

Detailed audit:
- see `docs/jj-do-try-audit.md`

Short version:
- active and speculative changes can likely become more `jj`-native
- archived try identity, try-set grouping, and promotion-by-task-local-id still appear to require a
  small `tjj` layer

### 6. Watcher and protected-path enforcement

What `tjj` needs:
- protected-path policy
- off-task restore
- lease-aware enforcement
- inspectable runtime state

Classification:
- restore mechanics: `native jj`
- enforcement loop and policy: `thin wrapper`
- protected-path policy and lease authorization: `must remain tjj state`

Why:
- `jj restore` is the substrate
- "restore protected paths unless a task-scoped `do` or try is authorized" is product policy

### 7. Templates

What `tjj` needs:
- default task template
- overlay templates for new task envelopes

Classification:
- `must remain tjj state`

Why:
- task authoring templates are outside `jj`

### 8. Acceptance and audit artifacts

What `tjj` needs:
- programmatic acceptance items
- audited acceptance items
- signed audit artifacts
- privileged auditor model

Classification:
- `must remain tjj state`

Why:
- this is core `tjj` workflow product behavior, not VCS behavior

### 9. Recovery and operator safety

What `tjj` needs:
- safe operator recovery
- auditable semantics around reversing mistakes

Classification:
- operation history and restore substrate: `native jj`
- product-facing recovery guidance and wrapper commands: `thin wrapper`

Why:
- `jj undo`, `jj op log`, and `jj op restore` already exist
- `tjj` should surface and leverage them instead of inventing parallel recovery semantics

### 10. Publication and Git interop

What `tjj` needs:
- move task-related work toward publishable Git refs
- keep Git compatibility

Classification:
- bookmarks and Git push/fetch: `native jj`
- task/bookmark naming conventions and publish policy: `thin wrapper`

Why:
- `jj bookmark` and `jj git push` already provide the underlying interop model
- `tjj` may still want conventions like task-derived bookmark naming

### 11. Retrieval packets and local context injection

What `tjj` needs:
- build local retrieval/context packets before mutation
- use repo/task/local intent as inputs

Classification:
- `must remain tjj state`

Why:
- this is not a VCS concern at all

## High-Value Simplification Targets

These are the areas most likely to collapse meaningfully into native `jj` without violating the
spec:

1. Local speculative execution (`do` / `try`) payload representation
   - strongest candidate to replace patch archival with native `jj` changes

2. Workspace/change orchestration
   - stronger use of `jj workspace` and working-copy semantics

3. Recovery UX
   - lean more on `jj undo`, `jj op log`, and `jj op restore`

4. Publication/bookmark workflow
   - use native bookmarks and `jj git push` more directly

## Current Implementation Pressure Points

These are the code areas most likely to change if the `jj`-native pass is real:

- `src/cli/src/local.rs`
  - still carries custom local runtime state and try-set orchestration, even after moving archived tries to native `jj` changes
- `src/cli/src/workspace.rs`
  - still persists task binding separately from native `jj workspace` metadata
- `src/cli/src/watch.rs`
  - correctly uses `jj status` and restore-style enforcement, but still owns policy/runtime state
- `src/cli/src/vcs.rs`
  - already thin around native `jj` commands

This split is important:
- the low-level `jj` adapter is already fairly native
- the higher-level workflow/runtime model is where most custom-VCS scaffolding still lives

## Areas That Should Not Be Rewritten Away

These are core `tjj` product surfaces and should not be mistaken for accidental scaffolding:

- task files and task graph
- acceptance model
- audit artifact verification
- protected-path policy
- watcher authorization rules
- retrieval/context packet generation
- archived try catalog and task-scoped try ids if the spec keeps them

## Bottom Line

The broad answer is:

- `tjj` should become much more `jj`-native in its execution substrate
- but it should not try to disappear into `jj`

The right boundary is:

- `jj` owns change/workspace/bookmark/recovery primitives
- `tjj` owns task intent, policy, acceptance, authorization, and user-facing workflow semantics

## Recommended Next Step

Do the implementation work in this order:

1. prototype `do` / `try` on top of native `jj` changes
2. audit workspace/task binding against `jj workspace` semantics
3. audit bookmark/publication flow against native `jj bookmark` + `jj git push`
4. only then keep simplifying Rust structure that will survive those boundary decisions
