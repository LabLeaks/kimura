# Product

## What `tjj` Is

`tjj` is a task-scoped workflow engine for disciplined software execution on top of `jj`.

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

That means:
- every meaningful change starts from a task
- the task contract is immutable once created
- task context is injected at start, not reconstructed later
- child tasks inherit parent context unless deliberately isolated in a future explicit escape hatch
- task execution happens in an explicit task-world path, not by pretending the host repo root means different things to different sessions
- local edit intent is explicit through `do` / `try` / `done`
- protected repo edits are watcher-enforced
- acceptance follows the declared acceptance contract, not memory
- required checks and reviews are enforceable when declared
- review flow must be usable by both human reviewers and privileged reviewer agents
- failed reviews should produce reusable refinement feedback, not dead-end rejection
- review signing secrets should live in user-local XDG state, not in repo-local files
- review packet preparation and privileged signing are separate actions
- ordinary coding agents should be denied privileged signing by agent policy/sandboxing, not by overstating what the local CLI can guarantee
- if the task contract is wrong, replace it with a new task and cancel the old one instead of rewriting history
- correctness should come from launcher routing and capability enforcement, not from relying on humans or agents to remember the right path

## Core Product Principles

### Task-first model

Users should think in tasks, not raw `jj` workspaces or bookmarks.

An active task maps onto:
- one underlying workspace home
- one primary live `jj` change
- one explicit task-world execution path

But those are substrate, not the product object.

### `jj`-native substrate

Where `jj` already has a primitive, `tjj` should wrap, constrain, and explain it rather than building a parallel VCS.

Primary substrate areas:
- changes
- workspaces
- recovery via operation log
- restore/status/diff inspection

### Durable workflow state

Some concepts must remain `tjj`-native product state:
- task files and task graph
- immutable task contracts
- review artifacts
- retrieval packets
- watcher policy and task-world capability authorization
- archived try catalog and task-scoped try ids
- task rollup provenance

### Fractal integration model

Tasks are not only execution units. They are also the unit of local integration discipline.

That means:
- subtasks are dependent work, not loose tags
- descendant tasks are accepted before their parent can be accepted
- descendant tasks inherit parent execution context by default
- descendant work rolls up into the parent before the parent rolls up further
- higher-level integration should still be expressible in tasks rather than only raw `jj` revisions

## Product Split

### `tjj`

Owns:
- repo config parsing
- task files
- `jj` bindings
- local workflow semantics
- watcher enforcement
- check evaluation
- review artifact verification
- human- and agent-usable review entrypoints

### `tjj-codex`

Owns:
- Codex-native bootstrap/reminder behavior
- project-level defaults and policy wiring for the privileged review-signing execution path
- Codex-specific usage guidance

## Adoption Rule

Operationally risky workflow behavior should be proven in a dedicated testbed before being relied on in important adopter repos.

That includes:
- watcher enforcement
- failure-path recovery
- check/review/signoff accept behavior
- self-hosting and agent-flow experiments

## Current Product Focus

Current priority is to align the implementation with the task-first, `jj`-native model without changing the product contract.

That means:
- clarify the full `jj` / `tjj` boundary
- preserve the spec
- remove redundant custom VCS-like scaffolding
- center the execution model on explicit task-world paths plus capability-based enforcement
- deepen spec-level test coverage as implementation shifts
