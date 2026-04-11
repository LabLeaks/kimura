# `jj` / `tjj` Mapping

This document makes the intended boundary explicit.

The short version is:

- `jj` owns VCS substrate
- `tjj` owns workflow semantics
- users think in `tjj` tasks, not `jj` workspaces

## Core rule

In `tjj` terms, the execution primitive is the task.

An active task maps onto:
- one underlying `jj` workspace home
- one primary live `jj` change

But that does **not** make `workspace` a first-class `tjj` concept.

The intended UX is:
- users reason about tasks
- `tjj` manages underlying workspace mechanics
- raw `jj` workspace identity is mostly substrate and debugging detail

## Mapping

### `jj` workspace -> `tjj` task execution home

`jj` workspaces are the underlying isolation/container mechanism.

In `tjj`:
- a task gets one workspace home while active
- `task start` should create or reuse that home
- launching `task start` from some random underlying `jj` workspace should not silently redefine the
  task model around that workspace

Implication:
- the product surface should stay task-first
- workspace relocation, if allowed at all, should be explicit task behavior, not incidental binding

### `jj` change -> active task/change payload

The live contents of active work belong to native `jj` changes.

In `tjj`:
- task metadata binds to the live `jj` change
- `do` / `try` / `done` are workflow semantics around that native change state

### `jj` bookmark -> publication substrate

Bookmarks are native `jj` / Git interop substrate.

In `tjj`:
- bookmark naming and publication policy belong to the workflow layer
- bookmark identity is not task identity

### `jj undo` / `jj op log` / `jj op restore` -> recovery substrate

Recovery should lean on native `jj` operation history.

In `tjj`:
- user guidance and safety policy may wrap those commands
- but `tjj` should not invent a second recovery system

### Task file -> durable workflow record

The task file remains `tjj` product state.

It owns:
- intent
- context
- acceptance
- audit-relevant state
- durable local history
- archived try catalog

This is not `jj` state.

### Watcher / lease / protection policy -> `tjj` workflow policy

Protected-path rules, leases, and restore authorization are `tjj` concerns.

`jj restore` is the substrate.
The policy deciding when to restore is not.

## Product-language rule

When writing `tjj` product docs:

- prefer `task` over `workspace`
- treat `workspace` as substrate unless the audience is explicitly operator/debugging oriented
- do not casually describe `task` and `workspace` as co-equal first-class user objects

## Current implementation gap

The intended model is task-first:
- `task start <id>` should create or reuse the task's underlying workspace home

Current implementation is not fully there yet:
- some code paths still bind the task to the current underlying `jj` workspace

That behavior should be treated as provisional implementation detail, not the target product model.
