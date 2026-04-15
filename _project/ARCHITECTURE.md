# Architecture

This document defines the structural architecture tree for `special modules`.

Concrete module ownership should live next to implementation in source-local
`@module` and `@implements` tags. Behavioral contract remains in `specs/`.

The current target is the runtime-state-machine hybrid from
`adrs/0002-runtime-state-machine-hybrid.md`:
- thin edge modules for CLI parsing and rendering
- explicit runtime cores for guarded workflow transitions
- bounded domain modules for durable task structure and planning
- substrate adapters for JJ, filesystem, XDG state, and serialization

### `@area KIMURA`
Top-level kimura architecture.

### `@area KIMURA.EDGE`
User-facing edge layer for CLI parsing, command routing, and rendering.

### `@area KIMURA.EDGE.COMMANDS`
Command handlers that translate CLI inputs into application calls.

### `@area KIMURA.EDGE.RENDER`
Renderers that format user-facing results from domain and runtime read models.

### `@area KIMURA.RUNTIME`
Runtime workflow layer for guarded transitions and authority-sensitive state.

### `@area KIMURA.RUNTIME.WATCH`
Watcher reconciliation over JJ-visible changes using runtime policy from the owned cores.

### `@area KIMURA.DOMAIN`
Durable task, lineage, and rollup structure that does not need full state-machine machinery.

### `@area KIMURA.SHARED`
Shared type surfaces that bridge runtime, domain, substrate, and edge layers without owning workflow policy.

### `@area KIMURA.SUBSTRATE`
Adapters for JJ, filesystem, persistence, XDG state, and wire serialization.

### `@area KIMURA.SUBSTRATE.WIRE`
On-disk DTO and serialization boundaries for repo-local and XDG-backed state.

### `@area KIMURA.TESTS`
Integration and contract tests that verify the owned product, runtime, and substrate modules.

### `@area KIMURA.TESTS.SUPPORT`
Shared integration-test harness helpers for process execution, repo setup, and workspace fixtures.
