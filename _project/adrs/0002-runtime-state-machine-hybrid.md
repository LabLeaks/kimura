# ADR 0002: Runtime State-Machine Cores with Bounded-Domain Glue

This ADR records the intended architecture target for the post-feature-pass
refactor. It is not the canonical product contract. Exact behavior remains in
`specs/`.

## Status

Accepted

## Context

`kimura` now has enough real workflow surface that the architectural pain is
obvious:
- task-workspace lease ownership
- ordinary session credentials
- active local execution authorization
- watcher rollback policy
- `do` / `try` / `done` / `undo` / `redo`
- task check / approval / accept
- recovery-key forced pause/cancel

These behaviors are all live and tested, but the code shape still spreads the
runtime concepts across too many modules and helper layers. The worst seams are
not ordinary data modeling problems. They are guarded transition problems.

At the same time, not every subsystem wants full state-machine machinery.
Durable task contract, task graph, rollup planning, rendering, and JJ substrate
adaptation are better modeled as bounded-domain modules with explicit APIs.

The architecture therefore needs to acknowledge two truths at once:
- several runtime subsystems already behave like state machines
- the whole repo should not become one giant state-machine engine

## Decision

Use a hybrid architecture:
- **state-machine cores** for the critical runtime and authority subsystems
- **bounded-domain modules** for durable structure, planning, rendering, and substrate glue

The canonical target is a layered system with:
- a thin edge layer for CLI parsing and rendering
- explicit runtime state-machine cores for guarded workflow transitions
- bounded domain modules for durable task structure and planning
- substrate/infrastructure modules for JJ, filesystem, XDG state, serialization, and signing

The architecture should be described and enforced in terms of module ownership and
dependency direction rather than only file names.

## Canonical Module Map

### 1. Edge Layer

This layer translates between CLI/user surfaces and application/domain surfaces.

Owns:
- `cli.rs`
- `commands/*`
- `render/*`

Rules:
- command modules parse flags, choose use cases, and map errors
- render modules format user-facing output only
- edge modules do not mutate repo state directly
- edge modules do not read or write TOML/JSON directly
- edge modules do not call JJ directly

### 2. Runtime State-Machine Cores

These modules own guarded transitions, runtime state, and transition effects for
the parts of `kimura` that are inherently stateful.

### State-machine cores

These subsystems should be modeled around explicit states, transitions, guards,
and effects.

1. `workspace_lifecycle`
- owns:
  - task-workspace lease ownership
  - pause/resume/start/switch
  - session rotation
  - shell handoff
  - workspace friction
  - managed task-workspace creation/binding
- does not own:
  - `do` / `try` topology
  - approval
  - rollup policy

Primary states:
- no active task-workspace lease
- active leased task workspace
- paused task workspace
- stranded task workspace requiring recovery

Primary transitions:
- start
- resume
- pause
- switch
- recover-forced-pause
- recover-forced-cancel

2. `local_execution`
- owns:
  - `do`
  - `try`
  - `done`
  - `undo`
  - `redo`
  - mainline checkpoint history
  - archived-try topology
  - active execution authorization
- does not own:
  - task-workspace lease ownership
  - recovery override
  - acceptance status

Primary states:
- no active local execution
- active `do`
- active `try`
- one redoable undone `do`

Primary transitions:
- `do`
- `try`
- `done`
- `undo`
- `redo`
- try promotion
- archived-try recording
- execution-authorization acquire/release

3. `acceptance`
- owns:
  - checked-state digest
  - approval-pending vs approval-satisfied state
  - accept decision
  - privileged approval artifact verification
- does not own:
  - task creation/archive/fork
  - workspace routing
  - general task graph mutation

Primary states:
- unchecked
- checked for digest X
- approval pending
- ready to accept
- accepted

Primary transitions:
- check
- approval attestation verification
- accept

4. `recovery`
- owns:
  - exceptional recovery-key validation
  - forced pause/cancel authorization
  - recovery artifact recording
- does not own:
  - ordinary runtime progression
  - a second normal lifecycle path

Primary states:
- ordinary authority intact
- authority lost / stranded
- recovery override in progress
- recovered/closed back into normal lifecycle

### Bounded-domain modules

These should remain ordinary modules with clear APIs rather than full transition
engines:
- `task_contract`
- `task_graph`
- `rollup`
- `vcs`
- `render`
- `commands`

More specifically:

1. `task_contract`
- owns:
  - task metadata shape
  - immutable contract fields
  - template application
  - contract digest
- does not own:
  - runtime state transitions
  - JJ operations

2. `task_graph`
- owns:
  - parent/subtask relations
  - dependency relations
  - fork lineage relations
  - rollup candidate/topology reasoning
- does not own:
  - workspace routing
  - local execution state

3. `rollup`
- owns:
  - rollup planning
  - rollup validation
  - rollup provenance recording
  - child/parent/base integration policy
- does not own:
  - task-workspace lease/session control
  - local execution state transitions

## Substrate And Infrastructure

The following should be treated as infrastructure/adapters, not policy owners:
- `vcs`: JJ/Git substrate operations only
- `task_store`: task-file persistence and lookup
- `workspace`: managed workspace filesystem operations
- `state`: XDG state roots and secret-file helpers
- `wire/*`: DTOs and on-disk serialization boundaries
- signing/audit helpers

These modules may know about file formats, shells, subprocesses, and paths.
They should not decide workflow policy.

## Design Principles

### 1. Task contract is shared durable input, not a runtime aggregate

Runtime cores read the task contract and task status as input. They do not each
own a separate task copy or task transition language.

### 2. Workspace lifecycle and local execution remain separate

The repo previously overloaded "lease" because two different concerns were mixed:
- workspace ownership and session routing
- active write authorization for `do` / `try`

The architecture must keep those separate:
- workspace lifecycle owns ordinary task occupancy
- local execution owns write authorization and execution topology

### 3. Watcher is a policy reconciler, not a domain owner

Watcher should consume:
- workspace lifecycle state
- local execution authorization state
- JJ-visible changes

Watcher should not be the place that defines runtime policy. Its job is to
reconcile unauthorized JJ-visible writes by restoring them and recording that
restore.

### 4. Recovery is a constrained override

Recovery is not a second general workflow. It validates exceptional authority,
revokes or closes stranded ordinary authority, and then returns control to the
normal lifecycle surfaces.

### 5. JJ remains substrate, not competing workflow policy

Use JJ directly for:
- workspaces
- change creation/editing
- duplicate/squash/restore
- status/diff/root identity

Mirror JJ-backed data into `kimura` state only when that mirror has a distinct
product purpose such as:
- local execution history rendering
- archived-try lineage
- task-local auditability

Do not create a second competing JJ-like model in `kimura`.

### 6. Runtime policy must flow inward, not sideways

The canonical dependency direction is:
- edge -> application/runtime/domain -> substrate/infrastructure

In practice:
- `commands/*` may call `workspace_lifecycle`, `local_execution`, `acceptance`,
  `recovery`, `task_contract`, `task_graph`, or `rollup`
- runtime/domain modules may call `task_store`, `workspace`, `state`, `vcs`,
  and signing helpers
- runtime/domain modules should not call `render/*` or `commands/*`
- substrate/infrastructure modules should not call back up into runtime/domain

### 7. Watcher is downstream of policy

Watcher must consume read models from:
- `workspace_lifecycle`
- `local_execution`
- JJ-visible workspace state

Watcher should not derive lifecycle policy from scratch and should not become a
shadow owner of authorization semantics.

### 8. Cross-cutting concerns should be named and contained

The important cross-cutting concerns are:
- authorization
  - split into workspace lease ownership, local execution authorization,
    approval authority, and recovery authority
- persistence
  - task files, runtime local files, XDG state, recovery artifacts
- substrate effects
  - JJ operations, shell invocation, process spawning, permission friction
- auditability
  - fork provenance, rollup provenance, check digests, recovery artifacts

These should each have clear homes. No single helper module should own all four.

## Current-To-Target Mapping

The current code should be decomposed approximately as follows:

- `task_workspace.rs`
  - split into `workspace_lifecycle` plus lower-level workspace substrate helpers
- `task_runtime.rs`
  - split across `workspace_lifecycle`, `recovery`, and small shared runtime helpers
- `local.rs`
  - becomes the nucleus of `local_execution`
- `watch.rs`
  - remains watcher/reconciler but should depend on read models from the runtime cores
- `acceptance.rs`
  - becomes the nucleus of `acceptance`
- `task.rs`
  - split into `task_contract`, `task_graph`, fork/rollup support, and acceptance/task glue
- `execution_auth.rs`
  - belongs with `local_execution` authorization, not generic task-workspace lease state
- `lease_registry.rs` and `lease_session.rs`
  - belong with `workspace_lifecycle`
- `model.rs`
  - should be decomposed so each domain owns its own core types rather than one global type bucket
- `wire/*`
  - should remain serialization-boundary DTOs, not domain logic owners

## Refactor Order

The first refactor slices should be:

1. `workspace_lifecycle`
- extract start/pause/resume/switch/recovery-entry transitions
- centralize lease ownership, session rotation, shell handoff, and workspace friction

2. `local_execution`
- extract `do` / `try` / `done` / `undo` / `redo`
- centralize topology, execution authorization, and JJ restore/promotion flows

3. `watch_enforcement`
- reduce watcher to a consumer of workspace lifecycle + local execution policy
- keep JJ-visible restore logic here, but not the lifecycle rules themselves

4. `acceptance`
- isolate checked-state digest, approval artifact handling, and accept decision

5. `recovery`
- isolate recovery-key validation and forced close behavior so recovery stops
  reaching through mixed runtime helpers

6. `vcs` audit
- collapse JJ mechanics behind one clear substrate surface
- remove accidental mirrors of JJ-native state where `kimura` adds no distinct meaning

7. `model` breakup
- move core types next to their owning domains
- leave shared wire DTOs and simple shared enums only where cross-domain reuse is real

## Consequences

Benefits:
- the most failure-prone runtime areas get explicit transition boundaries
- terminology stops drifting across modules
- watcher, pause/resume, do/try, approval, and recovery stop fighting each other
- future architectural documentation can describe the code honestly

Costs:
- this is a real refactor, not just file shuffling
- intermediate moves must preserve live spec behavior while seams are extracted
- some helper APIs and result types will be rewritten or deleted

## Rejected Alternatives

### Single repo-wide state-machine core

Rejected for now because it adds too much machinery to domains that are better
expressed as durable data and policy modules.

### Pure bounded-context refactor with no explicit state-machine cores

Rejected because it would keep under-modeling the runtime and authority seams
that are already defined by guarded transitions.
