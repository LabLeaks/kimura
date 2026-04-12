# kimura Change Model

This is supporting design detail for the local change layer.

Canonical living product truth lives in:
- [`../specs/`](../specs/)

## Purpose

A task is the durable contract and context envelope.
`do` / `try` / `done` are the smaller local execution controls inside that task.

## Commands

- `kimura do "description"`
  - starts a fresh active linear local change
  - emits the local retrieval packet

- `kimura try "description"`
  - starts or continues a speculative try set from one shared origin

- `kimura do --this`
  - promotes the active try into the linear `do`

- `kimura do --try <id>`
  - promotes an archived try into the linear `do`

- `kimura done`
  - closes the active `do`
  - records a durable task-local checkpoint
  - does not accept the task

## Durable State

The task stores:
- `[[do_history]]` checkpoints
- `[[archived_tries]]` entries

Archived tries keep task-scoped ids and point at native `jj` changes/commits.

## Retrieval Contract

`do` emits a retrieval packet containing:
- task identity
- task description
- current workspace/change binding
- local intent
- context refs/guidance
- planned work

Seed files and symbols are retrieval anchors, not write allowlists.
