# tjj Schemas

This is supporting schema/reference material.

Canonical living product truth lives in:
- `../_project/SPEC.md`

Use:
- TOML for human-authored repo config and task files
- JSON for machine-produced signed audit artifacts

## Repo config

File:
- `.tjj.toml`

## Task file

File:
- `.tjj/tasks/42.toml`

The task file is the primary execution object.
It should answer:
- what change is being attempted
- what context must travel with that work
- what acceptance must be satisfied before closure

MVP task shape should cover:
- identity
- human description
- planned work
- task context pack
- `jj` binding
- durable local checkpoint history
- acceptance
- closeout

Important:
- the task file is canonical task metadata
- it is not per-agent state
- multiple agents may collaborate on the same task
- so agent ownership should not be modeled as the primary schema concept

## Audit artifact

File:
- `.tjj/audits/42/audit.json`

The current MVP command surface implied by these schemas is:
- `tjj watch add`
- `tjj watch remove`
- `tjj watch list`
- `tjj task create`
- `tjj task start`
- `tjj task status`
- `tjj task cancel`
- `tjj task audit`
- `tjj task close`

Lifecycle intent:
- `watch add|remove|list` own the durable repo-local protection policy in `.tjj.toml`
- `task create` authors the task envelope and returns a task id
- by default, `task create` should inherit `parent_task` from the current active task context when one exists
- `task create --template <path>` should merge a partial task template into the new task envelope without overriding task identity or graph binding
- `task start` binds a workspace to an existing task and must emit the execution brief immediately
- `task cancel` is the universal abandon/remove verb:
  - hard delete draft/unstarted tasks
  - cancel + archive tasks with execution history by default
  - allow `--no-archive` as the explicit destructive override
  - archived task records move under `.tjj/tasks/archive/<task-id>.toml`
- `task close` is an adjudication step, not a blind status change

## Repo-local state

In addition to the human-authored config and task files, MVP uses:
- `.tjj/workspaces/<workspace-name>.toml`
- `.tjj/runtime/ids/task.toml`
- `.tjj/runtime/leases/<workspace-name>.toml`
- `.tjj/runtime/watch/<workspace-name>.toml`

Purpose:
- record the active task binding for the current workspace
- record the monotonic next task id allocator state
- record the active task-scoped write lease for the current workspace
- record watcher runtime state and session-local overlay state for the current workspace

This is operational state, not canonical task metadata.

Important:
- workspace state is task binding, not agent binding
- only one task is active at a time within a workspace
- multiple agents may still share that workspace when they are intentionally collaborating on the same task

## Versioned vs local

Versioned repo artifacts:
- `.tjj/tasks/`
- `.tjj/tasks/archive/`
- `.tjj/audits/`

Local-only operational or sensitive state:
- `.tjj/workspaces/`
- `.tjj/runtime/ids/`
- `.tjj/runtime/leases/`
- `.tjj/runtime/watch/`
- `.tjj-secret`

This split is intentional:
- task files are the durable work record
- audit artifacts are durable adjudication records and useful input for improving future guidance
- task-id allocator state is machine-local operational state
- workspace bindings are machine-local execution state
- lease runtime state is machine-local authorization state
- watcher runtime state is machine-local execution state
- the secret must remain local and permission-gated

## Current MVP schema intent

At MVP, the task file should stay small and practical.

### Identity
- `version`
- `id`
- `title`
- `status`

Identity rule:
- `id` is the only canonical task identifier
- `title` is part of the immutable task contract
- file paths should use only the stable task id

### Human intent
- `description`
- `planned_work`

Task templates may provide these fields as reusable defaults.

### Graph
- `parent_task`
- `depends_on`

### Context pack
- `[context]`
  - `refs`
  - `guidance`

Task templates may also provide this section as a reusable context pack.

This is the contextually augmented part of the model.
The task should carry the specific contracts, specs, patterns, invariants, and standards needed to execute the slice cleanly.

Important boundary:
- `context` is initiator-provided execution context
- it is passed down so the executor starts with the right material
- it is not itself an enforcement surface
- anything that must gate closeout belongs in structured acceptance or future structured constraint fields

### VCS binding
- `[jj]`
  - `workspace`
  - `change_id`
  - `bookmark`

This is what makes `tjj` VCS-first rather than ticket-first.

### Local checkpoint history
- `[[do_history]]`
  - `description`
  - `workspace`
  - `change_id`
  - `recorded_at`

`done` appends to this history.
This is durable task-local history, not machine-local runtime state.

### Archived tries
- `[[archived_tries]]`
  - `id`
  - `workspace`
  - `description`
  - `origin_commit_id`
  - `change_id`
  - `commit_id`
  - `created_at`

Archived tries are durable task-local history.
The payload is a native `jj` change/commit reference, while the task-scoped try id remains `tjj`
metadata.

### Acceptance
- `[[acceptance]]`
  - `id`
  - `type`
  - `description`
  - `command` or `auditor_profile`
  - `status`

Task templates may provide reusable acceptance defaults.

Acceptance is optional.
Some tasks will have:
- no acceptance items at all
- only programmatic checks
- only audited checks
- a mix of both

### Closeout
- `[closeout]`
  - `closed_at`
  - `landed`
  - `notes`
  - `archived_at`
  - `canceled_at`

## Future refinement direction

The likely next schema refinement is not "more planning fields."
It is making the context pack more explicit, for example by separating:
- contracts
- invariants
- implementation references
- style or standard references

But the MVP should first prove that a small `context` pack is enough before splitting it into more specialized fields.
