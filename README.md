# tjj / tjj-codex

Naming direction:
- `tjj` = the harness-agnostic core CLI and task/change engine
- `tjj-codex` = the Codex-specific plugin and integration layer around that engine

This repository is the standalone source tree for `tjj`.
Do not treat adopter-repo symlinks or mounts as the source of truth.

Short expansion:
- `Task Jujutsu`

Core idea:
- every meaningful change starts as an explicit task
- every task carries its own execution context
- every task closes through the acceptance it actually declares

Short framing:
- `tjj` is closer to a Linear/Jira-style unit of work for agents
- but it is VCS-first rather than ticket-system-first
- the task is not just a tracker entry, it is the bound execution context for the actual change

`tjj` is not:
- a ticket system
- a generic planner
- a replacement for tests
- a replacement for repo-specific product docs

It is a control plane for disciplined agentic execution.

Responsibility split:
- `tjj` CLI:
  - task files
  - repo config parsing
  - `jj` integration
  - watcher-based repo enforcement
  - command lifecycle like `init`, `watch`, `create`, `start`, `status`, and `close`
- `tjj-codex` plugin:
  - auditor-agent model
  - optional agent bootstrap/reminder behavior
  - Codex-specific usage guidance

Another way to say it:
- most issue trackers treat source control as downstream implementation detail
- `tjj` treats the task, the contextual references, and the underlying live `jj` execution state as
  one unit

## Why `tjj` exists

Normal repo discipline breaks down fast in agentic work:
- work starts without an explicit planned scope
- changes sprawl without clear closure
- checks are remembered inconsistently
- semantic drift slips through because only structural checks run

`tjj` exists to force a tighter lifecycle:
1. create a task with declared intent and context
2. start that task so `tjj` creates or reuses its isolated `jj` execution home
3. inject the task context into execution immediately
4. execute with the task's declared context
5. satisfy acceptance
6. close and land the task cleanly

This is the key product idea:
- the task is not merely metadata about work
- the task is the context pack used to execute work cleanly
- specs, invariants, contracts, patterns, and repo-specific standards travel with the task
- that context is initiator-provided and travels with the task into execution

## Core model

`tjj` has three main objects:

1. Repo config
- repo-specific workflow settings
- verification commands
- audit requirements
- canonical references and defaults

2. Task file
- the declared unit of work
- planned scope, context, and acceptance live here
- this is the agent-facing execution envelope, not just a planning note

3. `jj` binding
- each active task maps to a real `jj` change and one underlying workspace home
- optional parallel execution uses additional underlying `jj` workspaces, not ad hoc shared-tree
  edits
- users should still think in tasks, not raw workspaces

## Storage model

`tjj` intentionally splits durable records from local operational state.

Versioned repo artifacts:
- `.tjj/tasks/`
- `.tjj/audits/`

Local-only operational or sensitive state:
- `.tjj/workspaces/`
- `.tjj/runtime/ids/`
- `.tjj/runtime/leases/`
- `.tjj/runtime/watch/`
- `.tjj-secret`

Why:
- task files are the durable work record
- audit artifacts are durable adjudication records and useful input for improving future guidance
- task-id allocator state is machine-local operational state
- workspace bindings are machine-local execution state
- lease runtime state is machine-local authorization state
- watcher runtime state is machine-local execution state
- the secret must remain local and permission-gated

## Acceptance model

Acceptance items are typed:
- `programmatic`
- `audited`

Examples:
- `programmatic`: typecheck, deterministic tests, codegen freshness
- `audited`: semantic review against contracts, invariants, DX, or architecture rules

Acceptance is optional.
Some tasks may close with:
- no acceptance items
- only programmatic checks
- only audited checks
- a mix of both

The important rule:
- `tjj` does not hardcode what counts as acceptance
- the task defines that
- the repo config defines shared context and enforcement behavior

## Secret-backed audit signoff

Audited acceptance is not a free-form checkbox.

Planned model:
- only the auditor flow can read a repo-root `.tjj-secret`
- audited completion produces a signed audit artifact
- task close verifies signed audit artifacts before allowing closure
- the engine accepts valid pass artifacts, never the raw secret itself

This makes semantic acceptance enforceable instead of advisory.

Important:
- `tjj` cannot guarantee this by itself
- the trust boundary depends on Codex agent sandbox/configuration
- normal execution agents must be denied access to `.tjj-secret`
- only the auditor agent profile should be granted access

So this is a usage model:
- configure Codex so normal agents cannot read `.tjj-secret`
- configure a dedicated auditor agent that can
- route audited acceptance only through that auditor

## `jj` role

`tjj` uses `jj` as the local execution substrate because it matches the desired workflow better than plain branch discipline:
- explicit changes
- explicit workspaces for isolation
- easier task-to-change mapping
- git compatibility underneath

Default model:
- one active task -> one primary task home backed by a `jj` change plus underlying workspace
- multiple agents may share that task home when they are intentionally working on the same task
- optional parallel worker on a different task -> one additional underlying `jj`
  workspace/change derived from that task
- activation state is scoped to the task's workspace home, not repo-global
- task decomposition can nest indefinitely in the task graph
- raw workspaces stay operationally flat; child task workspace homes are created from the current
  state of the parent task's work rather than as literal nested workspaces

So the operating model is:
- issue-tracker-like task identity
- task-first execution on top of workspace/change-native substrate
- close/land semantics tied directly to VCS state

## Current scope

The current phase is active MVP implementation.

Operational adoption rule:
- `tjj` should have a dedicated low-risk testbed repo for hook rehearsal and destructive workflow checks
- important adopter repos should not be the first place those flows are activated

Planned MVP:
- `init`
- `do`
- `done`
- `watch start|status|stop`
- `watch add|remove|list`
- repo config schema
- task file schema
- `task create`
  - supports `--template <path>` for reusable task defaults
- `task start`
- `task status`
- `task cancel`
- `task close`
- `jj` integration
- signed audit artifact format
- colocated `git` + `jj` operation for the `tjj` source tree itself

Default task-graph rule:
- creating a task inside a workspace with an active task should assume the current active task as `parent_task`
- explicit flags can override that when a root task or different parent is intended

The MVP should document the required Codex-side setup for the auditor secret model, not pretend the plugin can enforce file permissions on its own.

Preferred format split:
- TOML for human-authored repo config and task files
- JSON for machine-produced signed audit artifacts

Locked MVP enforcement rule:
- repo edits must not persist outside `tjj`
- `tjj watch` is the primary enforcement mechanism
- if protected repo files change and there is no active task-scoped `do` lease:
  - the watcher restores the protected paths immediately
  - unauthorized persistent repo state does not remain in the working copy

Bootstrap rule:
- `tjj init` is the canonical bootstrap path for both adopter and testbed repos
- existing plain Git repos are first-class inputs, not a migration edge case
- fresh repos start with an empty protection list
- repo-local Codex plugin sources should live under `./plugins/<plugin-name>`
- `.codex/` is still the place for Codex config and example hook wiring

Codex integration note:
- the plugin is no longer the primary enforcement path
- Codex hooks are optional bootstrap/reminder helpers, such as idempotently starting `tjj watch`
- the Codex-specific hard requirement that remains is the auditor flow:
  - the privileged auditor agent reads `.tjj-secret`
  - the auditor produces signed audit artifacts
  - `tjj` core verifies those artifacts during close

## Repo integration

`tjj` is intended to be reusable across repos, but this repository should be developed directly.

Repo-specific behavior should live in repo config, not in hardcoded plugin logic.

Detailed design material lives under:
- `docs/`
- `examples/`

Implementation source should live under:
- `src/`

Current transition plan:
- Rust CLI under `src/cli/`
- temporary Python scaffolding under `scripts/`

Current implementation note:
- the `tjj` source tree now has its own standalone repo context and should not be edited through adopter-repo symlinks
- the CLI has been refactored into smaller command/render modules and currently passes `cargo check`
- the CLI command contract now uses `clap`
- the current major product pass is confirming the full `jj` / `tjj` boundary and moving the
  execution substrate toward thinner native-`jj` wrappers without changing the spec
- the watcher worker loop, policy editing, detached start, overlays, heartbeat status, and stop flow exist
- detached `watch start` has been validated in a normal shell flow outside the Codex exec harness
- protected off-task restore has also been proven in the dedicated `tjj-testbed` repo
- task identity is intentionally minimal:
  - task ids are plain auto-increment integers
  - try ids are plain auto-increment integers scoped to a task
  - titles are mutable display text, not identity
- task ids are monotonic within a repo checkout and do not reuse deleted draft ids
- task cancel semantics now exist:
  - drafts delete by default
  - started tasks archive by default under `.tjj/tasks/archive/`
  - cancel clears active workspace/runtime bindings for the canceled task
- minimal explicit task-scoped lease commands exist:
  - `do`
  - `done`

Current planning refs:
- `_project/PRODUCT.md`
- `_project/SPEC.md`
- `_project/BACKLOG.md`
