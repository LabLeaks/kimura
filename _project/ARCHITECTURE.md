# Architecture

This document is for principles, design intent, and boundary rationale.

The actual architecture tree is materialized in source-local `@module` and
`@implements` tags next to code. Behavioral contract remains in `specs/`.

## Core Shape

`kimura` is organized as a runtime-state-machine hybrid:
- thin edge modules for parsing and rendering
- explicit runtime cores for guarded transitions
- bounded domain modules for durable task meaning and lineage
- substrate adapters for JJ, filesystem, XDG state, and serialization

This is intentional. The repo should not pretend that runtime workflow is just
utility code, but it also should not force every durable concept into one giant
state-machine core.

## Runtime Cores

The runtime layer owns the places where guarded transitions are the product:
- workspace occupancy and session routing
- intent-bearing local execution (`do` / `try` / `done` / `undo` / `redo`)
- readiness checking, approval artifacts, and acceptance
- recovery when ordinary authority is lost
- watcher reconciliation against runtime policy

These modules should make state transitions explicit and keep authority checks
close to the core that owns them.

## Domain Modules

The domain layer owns durable task meaning and lineage:
- immutable task contract
- task graph and lineage queries
- user-visible execution history
- task lifecycle actions like fork and cancel
- rollup planning and provenance

These modules should stay focused on durable structure and planning rather than
absorbing runtime state-machine concerns.

## Substrate Boundary

JJ is the primary substrate for repository, workspace, and graph mechanics.
`kimura` should lean on JJ wherever possible and only mirror JJ-backed data
when it adds distinct product value like task lineage, archived try topology,
or auditability.

Filesystem, XDG state, and on-disk DTO shapes are also substrate concerns.
Higher layers should depend on adapters, not raw shell commands or ad hoc file
layout knowledge.

## Edge Discipline

Command handlers parse and route. Renderers format externally visible results.
Neither side should re-derive workflow policy.

If a change needs business rules, authority checks, or task-state guards, it
belongs in a runtime or domain module instead of edge plumbing.

## Tests

Tests are part of the architecture, not residue outside it.

The integration suite should verify:
- the product contract
- the runtime boundaries
- substrate assumptions that are intentionally user-visible

Shared test support should stay harness-focused and avoid becoming a second
production policy layer.
