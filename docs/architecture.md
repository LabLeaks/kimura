# tjj Design

This is supporting design/reference material.

Canonical living product truth lives in:
- `../_project/PRODUCT.md`
- `../_project/SPEC.md`

## Goal

Build a reusable task/change workflow engine that makes contextually augmented, task-scoped execution explicit, auditable, and closeable.

Important split:
- `tjj` is the workflow engine
- `tjj-codex` is an optional Codex-native integration layer around that engine

The CLI owns:
- repo config parsing
- task files
- `jj` bindings
- watcher-based repo enforcement
- lifecycle commands
- audit artifact handling

The plugin owns:
- auditor integration model
- optional session-start bootstrap/reminder behavior
- Codex-side usage guidance

Current bootstrap note:
- this repository is now the standalone `tjj` source tree
- adopter repos should consume released or explicitly mounted copies, not act as the source-of-truth workspace

The intended mental model is:
- superficially, `tjj` resembles a lightweight Linear/Jira for agent work
- structurally, it is VCS-first rather than ticket-first
- the task is bound directly to the live change/workspace instead of merely describing work from afar
- in `tjj` product terms, the task is the execution primitive and `jj` workspaces are mostly hidden substrate

The engine should enforce:
- declared intent before implementation
- isolated `jj`-backed execution context
- watcher-backed protected-path enforcement
- typed acceptance criteria
- audited signoff where required
- clean close/land semantics

Operational adoption rule:
- prove watcher enforcement and destructive rollback behavior in a dedicated `tjj` testbed repo first
- then enable the same path in adopter repos

## Non-goals

`tjj` should not become:
- a generic issue tracker
- a repo-specific rules engine
- a substitute for deterministic tests
- a browser/testing framework
- a giant planning system

Repo-specific behavior belongs in repo config and task definitions.

Important anti-goal:
- `tjj` should not become a second planning system that sits beside the repo
- it should make the repo's actual working state legible and governable through a task primitive

## Primary concepts

### 1. Repo config

Proposed file:
- `.tjj.toml`

### 2. Task

Proposed location:
- `.tjj/tasks/42.toml`

Identity model:
- task ids are plain auto-increment integers
- titles are part of the immutable task contract, not identity
- task files should not encode mutable human labels into the canonical task path

The task is the primary execution object.
It should carry:
- intent
- scoped planned work
- contextual references
- acceptance
- binding to the active VCS working context

So the task is not just a ticket.
It is the execution envelope handed to an agent or subagent.

Important scope boundary:
- the task is the durable goal and safety boundary
- it is not the only local execution primitive

Inside a task, `tjj` also needs a smaller edit-intent layer:
- `do` for the active linear local change
- `try` for speculative alternatives from one shared local origin

### 3. Acceptance item

Acceptance items are typed:
- `programmatic`
- `audited`

Acceptance is optional.
The engine should not assume every task needs programmatic or audited gates.
If a task defines no acceptance items, `close` should still be able to succeed.

### 4. Audit artifact

Proposed location:
- `.tjj/audits/<task-id>/<acceptance-id>.json`

### 5. `jj` binding

Base model:
- one active task maps to one primary `jj` change and one underlying workspace home

Parallel model:
- multiple agents may share a task/workspace home when they are intentionally collaborating on the same active task
- task-parallel work may require additional underlying `jj` workspaces/changes
- many underlying `jj` workspaces may exist in parallel
- but `tjj` should keep the user-facing model task-first rather than workspace-first
- task decomposition may nest indefinitely
- that nesting lives in the task graph and change lineage, not in a literal nested-workspace structure
- child task workspace mechanics are substrate created from the current state of the parent task's work

This is the main architectural distinction from normal issue trackers:
- issue tracker first: task exists, then humans eventually map it onto source control
- `tjj`: task and source-control execution context are created together and stay coupled

Important UX rule:
- users should think about starting and moving tasks
- they should not need to think about raw `jj workspace` identity as a first-class `tjj` concept

### 6. Local change layer

Under the task, there is a smaller local execution layer:
- `do`
- `try`
- `done`

This layer exists because task-level intent is too broad to reliably steer local edits.

The local layer should provide:
- a declared local edit intent
- targeted retrieval/context injection before mutation
- reversible speculative branching when the local direction is uncertain

Key distinction:
- task = durable goal and acceptance boundary
- `do` = active linear local change boundary
- `try` = speculative alternatives from one local origin
- `done` = close the active `do`

### 7. Watcher enforcement

Primary enforcement model:
- `tjj watch` runs as a repo-local background process
- it watches protected repo surfaces
- if protected paths change without an active task-scoped `do` lease:
  - it restores the protected paths immediately

Important scope note:
- this is restore-after-write, not syscall-level write denial
- the contract is that unauthorized persistent repo state does not remain

## Auditor trust model

`tjj` should rely on Codex's native agent permission model, not invent a fake security boundary inside plugin code.

Planned pattern:
- repo contains a `.tjj-secret` file outside normal agent access
- normal execution agents cannot read it
- a dedicated auditor agent definition is the only agent allowed to read it
- audited signoff is only valid when produced through that auditor path

Engine/plugin split for audit:
- `tjj` only trusts valid signed pass artifacts
- `tjj` does not trust raw secret input
- `tjj` owns the signing contract, canonical payload shape, and verification logic
- `tjj-codex` is the layer that runs the dedicated auditor path and produces the artifact

## Lifecycle

### Init

`tjj init`
- bootstraps `tjj` inside the current repo
- should work in:
  - an existing `jj` repo
  - an existing plain Git repo by adopting colocated `jj`
  - an empty directory when an explicit `--vcs` mode is requested
- writes repo-local `tjj` state and optional Codex bootstrap examples

Important contract:
- Git compatibility is a first-class requirement
- users should not need to understand `jj` internals just to bootstrap `tjj`
- fresh repos start with no protected paths
- protection becomes explicit repo policy, not an init-time burden

### Watch

`tjj watch start`
- starts the repo-local watcher idempotently
- records runtime state locally
- becomes the primary enforcement mechanism for protected repo paths
- can accept session-local protection overlays without mutating repo policy:
  - `--add <scope>`
  - `--ignore <scope>`

`tjj watch status`
- reports whether enforcement is live
- should make the effective protection boundary inspectable:
  - repo policy
  - session overlay
  - effective protected scopes
  - effective ignored scopes

`tjj watch stop`
- stops the watcher explicitly

`tjj watch add <scope>`
- adds repo-local protection scope to `.tjj.toml`

`tjj watch remove <scope>`
- removes repo-local protection scope from `.tjj.toml`

`tjj watch list`
- shows the current repo-local protection policy

### Create

`tjj task create <title...>`
- creates the task envelope
- writes:
  - title
  - description
  - planned work
  - context pack
  - acceptance
- returns the new task id

Default parenting rule:
- if the current workspace already has an active task, new task creation should assume that task as `parent_task`
- `--parent <task-id>` should explicitly override the inferred parent
- `--no-parent` should force creation of a new root task

This is the initiator-side action.
It defines the unit of work before execution begins.

### Start

`tjj task start <task-id>`
- activates an existing task's execution home
- emits the task execution brief in the tool result
- the execution brief must include:
  - task identity
  - description
  - planned work
  - context pack
  - acceptance
  - current `jj` binding

This emission is mandatory, not optional.
The task context must enter agent context reliably at task start.

Target model:
- `task start` should create or reuse the task's underlying `jj` workspace/change home
- starting from an arbitrary raw `jj` workspace should not redefine the product model around that
  workspace

Current implementation gap:
- some flows still bind the task to the operator's current underlying `jj` workspace

This is the executor-side action.
In parent/subagent flows, the parent creates the task and the executor starts it.

### Status

`tjj task status`
- reports active task
- reports `jj` binding
- summarizes open acceptance

### Cancel

`tjj task cancel <task-id>`
- is the universal abandon/remove verb
- if the task is still draft or otherwise unstarted:
  - hard delete it
- if the task has real execution history:
  - mark it canceled and archive it by default

`tjj task cancel --no-archive <task-id>`
- forces hard deletion instead of archive
- should be treated as an explicit destructive override

Normal flow should still be:
- `create -> start -> work -> close`

Within `work`, the intended local command flow is:
- `do -> edit -> done`
- or `try -> try -> do --try <id> -> edit -> done`

### Close

`tjj task close`
- may include a completion note
- runs required programmatic acceptance
- triggers the auditor flow for required audited acceptance
- writes audit artifacts
- either:
  - closes the task if acceptance passes
  - or leaves the task open and returns structured failure reasons

So `close` is an adjudication step, not a free-form status change.

## Codex integration reality

Current official hook support matters:
- `UserPromptSubmit`
- `PreToolUse`
- `PostToolUse`
- `Stop`

But practical limitations exist:
- `PreToolUse` and `PostToolUse` are currently useful mainly for Bash interception
- there is no reliable generic post-edit hook for non-Bash edits

But hooks are no longer the primary enforcement model.

Their role is optional Codex ergonomics:
- `SessionStart` can idempotently start `tjj watch`
- other hook events can warn when watcher/bootstrap expectations are not met
- audited signoff still belongs to the Codex-specific auditor path

Adoption note:
- the first live watcher/bootstrap rehearsal should happen in a low-risk operational testbed repo
- real adopter repos should consume a rehearsed setup, not discover the model from scratch

## MVP enforcement decision

For `tjj` MVP, the primary rule is:
- no repo edits persist outside `tjj`

So the main enforcement path is:
1. `tjj watch` runs in the repo
2. the watcher checks protected repo paths for changes
3. the watcher checks whether an active task-scoped `tjj` lease for the current workspace is present
4. if not:
   - it restores the protected paths immediately

This is intentionally narrower than “prevent every side effect.”
The goal is that persistent repo state stays inside the `tjj` workflow.
