# Product

This document captures product framing for `kimura`.

It is not the canonical product contract.

Concrete current and future product behavior lives under:
- `../specs/` as live `@spec` and `@planned` claims

Use this file for:
- problem framing
- product principles
- ownership boundaries
- adoption strategy

`kimura` is the settled product identity for this repo. Any remaining `tjj`
references should be treated as legacy migration residue unless a section
explicitly discusses compatibility or on-disk state.

## What `kimura` Is

`kimura` is a task-scoped workflow engine for disciplined software execution on top of `jj`.

It is:
- VCS-first rather than ticket-system-first
- task-first rather than workspace-first
- dependency-aware rather than flat-task-only
- designed to make execution context, acceptance contracts, and acceptance explicit

It is not:
- a generic issue tracker
- a generic planning suite
- a replacement for tests
- a parallel VCS layered beside `jj`

## Problem

Normal agentic repo work fails in repeatable ways:
- work starts without explicit scope
- context does not reliably travel into execution
- local edits sprawl without a bounded unit of intent
- semantic checks are remembered inconsistently
- source-control state and task state drift apart
- protected repo surfaces can be edited outside an authorized execution path

## Product Goal

Make task-scoped execution explicit, auditable, enforceable, and acceptable.

Concrete behavior implied by this goal must be represented under `specs/`.

This file must not become a second behavioral contract or a hand-maintained list
of live/planned features.

## Core Product Principles

### Task-first model

The product is organized around tasks rather than raw `jj` workspaces or bookmarks.

An active task maps onto:
- one underlying workspace home
- one primary live `jj` change
- one explicit task-workspace execution path

But those are substrate, not the product object.

### `jj`-native substrate

`kimura` should prefer wrapping and constraining native `jj` primitives rather than inventing a parallel VCS layer.

Primary substrate areas:
- changes
- workspaces
- recovery via operation log
- restore/status/diff inspection

### Git-compatible local augmentation

`kimura` should be adoptable inside an ordinary Git repository by layering `jj`
locally on top rather than forcing a team-wide workflow migration.

The target operator story is:
- `kimura` and `jj` improve one contributor's local task isolation and local history quality
- teammates can keep using normal Git branches, PRs, and review flows
- remote collaboration stays legible even when only part of the team uses `jj` or `kimura`

Exact interop guarantees belong in `specs/` only when they are concrete enough to
state as live or `@planned` product claims.

### Durable workflow state

Some state remains `kimura`-native rather than purely JJ-native:
- task metadata and task graph
- immutable task contracts
- runtime workflow records and audit artifacts
- task-local execution history and lineage
- task rollup provenance

### Fractal integration model

Tasks are not only execution units. They are also the unit of local integration discipline.

Concrete rules for acceptance, inheritance, and rollup belong in `specs/`.

### Human-led collaboration over unattended handoff

The default `kimura` operating model should be human-led collaboration inside a
task workspace, not unattended multi-agent handoff.

The intended default is:
- a human shapes the task, context, and acceptance boundary
- a human and coding agent work together inside the prepared task environment
- `kimura` is usually invoked as a tool inside that human-plus-agent terminal or IDE session rather than as a standalone human-operated CLI workflow all day
- a human remains able to resume, redirect, review, or override the task at any point

Bounded autonomous handoff is still valid, but it is a narrower mode:
- delegated agent work should be simpler, well-scoped, and high-confidence
- delegated tasks should be explicit enough to complete without live steering most of the time
- reviewer and orchestrator authority should exist mainly to recover or close bounded work, not to normalize deep unattended agent trees

This means improving `kimura` should bias toward:
- better task shaping and context packaging
- clearer human resume/review/override flows
- trustworthy workspace isolation, recovery, and auditability
- occasional agent delegation for narrow work instead of assuming large autonomous DAG execution as the default story

Task-environment confinement should be understood as policy-shaped, not as blind
workspace-only lockdown:
- the leased task workspace remains the core writable work surface
- but real task execution may need explicitly granted side surfaces such as
  build outputs, tool caches, simulator/device artifacts, scratch space, or
  selected external folders
- secret-bearing and control-bearing state should be omitted or separately
  governed instead of bundled into a host-shaped environment by default
- task environments should still feel like working on the same machine and host
  toolchain, not like a heavyweight replacement for containers or VMs
- the point is project-scope and workflow authority separation, not pretending
  the task is running on a wholly different computer

That policy should eventually be first-class and capability-shaped:
- code view and task scratch are the baseline isolated surfaces
- secrets and workflow-control state are omitted by default
- same-machine toolchains remain available unless policy narrows them
- side surfaces such as caches, build outputs, simulators, and selected
  external folders should be granted by named capability classes rather than
  preset-specific path hacks
- task launch should reference named repo-defined task-environment policies
  rather than inventing per-task ad hoc policy blobs

The current recommended repo-level shape is deliberately small:
- `same-machine-base` for ordinary same-machine task work
- `same-machine-toolchain` when the task also needs host toolchain read roots
  and host OS temp/cache behavior
- `privileged-review` for review-side artifact/signing authority

Task-specific host readonly inputs and writable output folders should still be
granted explicitly per task or per repo policy rather than bundled into those
names by default.

## Product Split

### `kimura`

Owns:
- repo config parsing
- task files
- `jj` bindings
- local workflow semantics
- watcher enforcement
- check evaluation
- review artifact verification
- human- and agent-usable review entrypoints
- Codex launch presets, staged task context, and repo-local Codex policy wiring

## Adoption Rule

Operationally risky workflow behavior should be proven in a dedicated testbed before being relied on in important adopter repos.

That includes:
- watcher enforcement
- failure-path recovery
- check/accept behavior
- self-hosting and agent-flow experiments

## Self-Hosting Rollout

The current self-hosting rollout order is:
- first clean and stabilize the current foundation
- then finish the remaining dogfood-critical features
- then perform the broader architectural overhaul
- only then rely on `kimura` as the serious default dogfood workflow

That sequencing is recorded in more detail in:
- `prds/self-hosting-rollout.md`

## Current Product Focus

Current priority is to align the implementation with the task-first, `jj`-native model while keeping the contract explicit in `specs/`.

The immediate goal is:
- maintain canonical product claims under `specs/`
- attach honest proof to live claims through `@verifies` and `@attests`
- represent future-facing behavior as planned claims without pretending they are live

## Near-Term Product Reshaping

Given the current evidence, `kimura` should be reshaped around human-led
collaboration rather than deeper unattended agent orchestration.

Near-term product emphasis should be:
- make the human the default control loop for planning, steering, review, and recovery
- make shared human-plus-agent task workspace flow feel reliable and low-friction
- make bounded delegated agent work excellent for simpler, well-scoped, high-confidence tasks
- simplify the launch/runtime substrate around those collaborative and delegated cases
- keep override, recovery, and auditability first-class whenever delegated work stalls or drifts

Near-term de-emphasis should be:
- unattended multi-agent DAG execution as the default story
- deep orchestrator automation as a substitute for good task shaping
- automatic reviewer chaining as the normal workflow expectation

That reshaping should guide implementation choices:
- prefer `kimura` as an in-session tool surface for human-plus-agent collaboration rather than as a hand-driven standalone CLI being operated continuously by the human
- prefer one clear human-enter-and-collaborate path
- prefer one clear delegated-worker path for bounded work
- simplify launch/runtime paths until they are boring and trustworthy
- invest in task shaping, task summaries, review packets, and operator visibility in support of those flows before adding more autonomy

This file should stay at the level of product identity, principles, ownership
boundaries, and adoption strategy. Exact workflow guarantees, command behavior,
and state-machine rules belong in `specs/` and ADRs.

Related PRDs:
- `prds/self-hosting-rollout.md`
- `prds/git-jj-interop-adoption.md`
