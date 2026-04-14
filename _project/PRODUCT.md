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

### `kimura-codex`

Owns:
- Codex-native bootstrap/reminder behavior
- project-level defaults and policy wiring for the privileged review-signing execution path
- Codex-specific usage guidance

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

This file should stay at the level of product identity, principles, ownership
boundaries, and adoption strategy. Exact workflow guarantees, command behavior,
and state-machine rules belong in `specs/` and ADRs.

Related PRDs:
- `prds/self-hosting-rollout.md`
- `prds/git-jj-interop-adoption.md`
