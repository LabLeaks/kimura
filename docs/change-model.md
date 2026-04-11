# tjj Change Model

This is supporting design detail for the local change layer.

Canonical living product truth lives in:
- `../_project/SPEC.md`

## Why this layer exists

A task is too large to be the only execution primitive.

Tasks carry:
- durable goal
- broader intent
- contextual references
- acceptance criteria
- auditability

But agents fail at a smaller granularity:
- the immediate edit neighborhood
- the local invariant being changed
- the nearby code style and patterns
- the recent history of the file or symbol being touched

So `tjj` needs a second layer under the task:
- a small, reversible, context-enriched edit boundary

This layer is not a second task system.
It is the local execution/control layer inside a task.

## Core concepts

### Task

The durable goal and safety boundary.

A task owns:
- task intent
- task context pack
- task acceptance
- workspace/task binding
- durable task-local history

### Do

The active linear change boundary inside a task.

A `do` exists to:
- declare the intended local change
- trigger targeted pre-edit context retrieval
- wrap the current linear edit scope

`do` is not the task.
It is the current intended local step inside the task.

### Try set

An optional speculative branch set from one shared local origin.

A try set exists to:
- compare multiple local approaches
- preserve speculative diffs
- keep experimentation separate from the active linear path

### Archived try

A stored speculative diff tied to the task.

Archived tries:
- remain inspectable
- may be promotable later
- are not guaranteed to reapply cleanly against later task state

Identity model:
- task ids are plain auto-increment integers
- try ids are plain auto-increment integers scoped to the task
- the canonical archived-try reference is `<task_id>:<try_id>`, for example `1:2`

### Done

The close/checkpoint action for the active `do`.

`done` closes the current active linear change boundary.
It does not close the task.

## Retrieval model

The task context is broad.
The `do` context is local.

The purpose of `do` is not just diff wrapping.
The main value is local context injection before mutation.

Inputs to the `do` context builder may include:
- the natural-language local intent
- optional seed files
- optional seed symbols
- nearby definitions and references
- recent diffs touching the same area
- nearby tests
- nearby repo docs, patterns, or standards
- local style exemplars

Important rule:
- `--files` and similar inputs are retrieval anchors, not write allowlists

They help define the center of gravity for retrieval.
They do not lock the resulting edit set to only those files.

## Command semantics

### `tjj do "description"`

Starts a fresh active linear `do` from the current live task state.

It should:
- declare the intended local change
- build and emit the local retrieval packet
- open the active linear change scope

If a try set is currently active:
- archive the active try set
- return to normal linear mode
- start a fresh `do` from current live state

### `tjj try "description"`

Starts or continues a try set from the current live task state.

The first `try` in a set:
- records the shared try origin
- opens a speculative branch from that origin

A later `try` in the same set:
- archives the current speculative branch
- resets the workspace to the try-set origin
- opens a new speculative branch from that same origin

### `tjj do --try <id>`

Promotes a stored try into the active linear path.

It should:
- take the selected try diff up to its current point
- materialize it as the active `do`
- keep `done` as the only close verb

Promotion does not finalize anything.
After promotion, the agent may:
- continue editing
- run `done`
- or start a new try set from the promoted live state

Example:
- task `1` is active
- archived try `1` is indexed in task `1`'s durable `archived_tries` metadata and points at a native `jj` change
- `tjj do --try 1` promotes `1:1` into the active linear `do`

### `tjj done`

Closes the active `do` and records its resulting checkpoint/state.

The durable record of that checkpoint belongs to the task, not to local runtime state alone.
At minimum, the checkpoint record should capture:
- local intent/description
- workspace
- resulting `jj` change id
- time recorded

`done` does not close the task.
Task closure remains task-level.

## State invariants

- Every edit in protected repo space must happen inside an active task.
- Every edit in protected repo space should also be attributable to an active `do` or active try.
- Only one active `do` exists at a time within a task/workspace.
- A task may have zero or one active try set at a time.
- A try set has one immutable local origin.
- Starting a new `try` within the same try set resets to that try-set origin.
- `done` is the only command that closes an active `do`.
- `do --try <id>` activates a try as the current `do`; it does not close it.

## Relationship to nested tasks

Nested tasks and `do`/`try` solve different problems.

Nested tasks are for:
- decomposing goals
- isolating acceptance
- splitting ownership or execution over larger units of work

`do` and `try` are for:
- local edit intent
- local context retrieval
- reversible speculative execution

Tasks decompose goals.
`do` and `try` decompose local edit execution.

## Non-goals

This layer should not become:
- a micro-ticket system
- a mandatory file allowlist
- a magical replay engine for stale speculative diffs

If an archived try no longer applies cleanly:
- that is a normal divergence/conflict problem
- the system may help surface the diff
- but it should not pretend replay is guaranteed
