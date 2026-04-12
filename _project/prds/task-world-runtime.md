# PRD: Task World Runtime

## Status

Draft, active research and spike target

## Why This Exists

Directory-based `jj` workspaces are not enough for the `tjj` task UX.

The required UX is not simply:
- create another workspace directory
- tell the user or agent to `cd` into it

That leaves too much room for humans and agents to drift back into the repo root and work in the wrong world.

What `tjj` actually needs is an explicit task-world execution path plus strong authorization:
- when a task is active, the session should execute from the task's own project view
- humans and agents should see the same task-local tree for that session
- the rest of the host filesystem should remain normal
- writes outside the authorized task world should be rolled back immediately

This is now better understood as explicit session routing plus capability enforcement, not as a hidden project-root illusion.

## Product Goal

When a task becomes active, the execution session should run from an explicit task-world path for that task.

Concretely:
- inside the task world, the session's project root path resolves to the task-specific view
- outside the project root, the filesystem remains the host filesystem
- humans and agents can still use ordinary system tools and side effects outside the project root when desired
- the main thing being isolated is the project tree itself

## Required Properties

### 1. Same-world embodiment for humans and agents

The solution must work for both:
- humans
- agent harnesses

The task-world mechanism cannot be only a shell convenience for humans.
Agents must also be launched into the same transformed project world.

One immediate concrete target is Codex itself.
The Codex integration cannot assume that tool execution always happens inside one long-lived inherited shell.
That applies to nested Codex subagents as well as the top-level interactive agent.

### 2. Explicit task-world path

Each active task session must have an explicit task-world execution path.

That means:
- humans and agents should be launched into a task-specific project-root path
- host filesystem unchanged outside the project root
- task-specific tree visible at that task-world root inside the session

Concealing the host path is not the goal.
Correctness matters more than path illusion.

### 3. Parallel session isolation

The runtime must support multiple concurrent task sessions.

Concretely:
- multiple humans and agents may work in parallel
- each session must see its own task world as the canonical project view
- one task world's embodiment must not globally replace the project path for every other session
- the runtime therefore needs explicit per-session task-world paths, not a single process-external global remap

This requirement is central to the product model.

### 4. Normal system access outside the repo

The solution must not over-isolate.

It should preserve ordinary access to:
- system tools
- user home
- temp directories
- network and other external side effects when allowed by the session policy

The isolation target is the project tree, not the whole machine.

### 5. Strong task correctness

The runtime must reduce the chance that execution happens in the wrong task world.

That means:
- task-local execution should happen in the task world, not repo root
- humans and agents should not need to manually reason about random workspace directories
- the task world should be the default execution reality once a task starts

For agent integrations, this means task-world embodiment has to be enforced at the launcher/harness boundary, not just at a human shell boundary.

This also means watcher authorization cannot be a bare task lease.
The runtime needs a stronger session-scoped capability bound to the active `do` or active try inside the correct task world.

### 6. Compatibility with `jj`, tools, and editors

The runtime must preserve enough normal filesystem behavior for:
- `jj`
- editors
- watchers
- build tools
- test runners

If the runtime breaks these badly, it is not viable.

One concrete compatibility requirement is now explicit:
- the task-world view must not synthesize macOS sidecar artifacts like `._*` in ways that pollute repo state or confuse `jj`

One concrete enforcement requirement is also explicit:
- writes from the wrong task world must be rejected by watcher enforcement even if the task has a valid active `do` or try somewhere else
- host-repo writes outside the task-world runtime must still be restored immediately

### 7. Fast startup and teardown

The runtime must be lightweight enough for normal development usage.

It does not need to be zero-cost, but it must feel close enough to normal task start/stop to become the default path.

## Non-Goals

This is not trying to:
- replace `jj`
- replace the whole host filesystem
- build a general-purpose container system
- provide hard security isolation for the full machine

## Mainline Shape

The mainline architecture is now:
- explicit task-world paths
- task-aware launcher/harness routing for humans and agents
- capability-based watcher authorization tied to the active `do` or try
- host-repo rollback for writes outside the authorized task world

Optional supporting research:
- macOS userspace filesystem runtime experiments
- mounted task-world paths if they provide clear value without adding confusion or metadata corruption

FUSE-style filesystem embodiment is no longer the core product plan.
It is optional supporting research only.

## Minimal Spike Goal

The first spike work was useful to prove mount viability, but the critical unresolved questions are now higher-level than raw mounting.

The mainline work now needs to answer:
- how task-world paths are allocated and surfaced
- how launchers and harnesses route work into them
- how watcher capability validation works
- how parallel sessions stay isolated without pretending the same host path can mean different things globally

## Follow-On Questions After the Spike

1. What exact task-world path shape should `tjj` own?
2. How should Codex specifically route default per-call tool execution into the correct task world?
3. How should nested Codex subagents inherit or be assigned task-world routing?
4. Should `jj` itself run inside the explicit task-world path or directly against the underlying managed workspace?
5. How should task-world lifecycle be orchestrated for humans versus agents?
6. How should task-world session capability / heartbeat state be represented so watcher enforcement can distinguish the correct task world from the wrong one?
7. What fallback behavior exists when task-world routing is unavailable?
