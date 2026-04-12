# PRD: Task World Runtime

## Status

Draft, active research and spike target

## Why This Exists

Directory-based `jj` workspaces are not enough for the `tjj` task UX.

The required UX is not simply:
- create another workspace directory
- tell the user or agent to `cd` into it

That leaves too much room for humans and agents to drift back into the repo root and work in the wrong world.

What `tjj` actually needs is task-world embodiment:
- when a task is active, the session should experience the task's project view
- humans and agents should see the same project-local isolated world
- the rest of the host filesystem should remain normal

This is closer to project-root substitution than to a normal container.

## Product Goal

When a task becomes active, the execution session should behave as if the project root itself has been replaced by that task's isolated working tree.

Concretely:
- inside the task world, the project root path resolves to the task-specific view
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

### 2. Project-root substitution

The project root must present the task-specific view.

That means the runtime should behave like:
- host filesystem unchanged outside the project root
- task-specific tree visible at the project root inside the task session

This is the core requirement.

### 3. Parallel session isolation

The runtime must support multiple concurrent task sessions.

Concretely:
- multiple humans and agents may work in parallel
- each session must see its own task world as the canonical project view
- one task world's embodiment must not globally replace the project path for every other session
- the runtime therefore needs session-scoped embodiment, not a single process-external global remap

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

## Candidate Shape

The leading current candidate is:
- a macOS userspace filesystem runtime
- mounted or embodied as a project-root mirror/overlay-style view
- task-aware session launch for humans and agents

Current strongest substrate candidate:
- Fuse-T

## Minimal Spike Goal

The first spike should answer only the most basic viability question:

Can we mount a task-specific directory view at another path on macOS using the currently installed userspace filesystem substrate, with behavior good enough to treat that path as a project-root substitute?

The spike does not need to solve:
- full write support
- lifecycle integration with `tjj`
- editor integration
- agent launcher integration

It only needs to prove or disprove the basic filesystem embodiment idea.

## Follow-On Questions After the Spike

1. Should the task world reuse the canonical project path inside a transformed session, or operate at a task-world sibling path?
2. How does the runtime provide canonical-per-session embodiment for multiple parallel sessions at once?
3. How should Codex specifically route default per-call tool execution into the correct task world?
4. Should `jj` itself run inside the task world or directly against the underlying managed workspace?
5. How should task-world lifecycle be orchestrated for humans versus agents?
6. How should task-world session capability / heartbeat state be represented so watcher enforcement can distinguish the correct task world from the wrong one?
7. What fallback behavior exists when the task-world runtime is unavailable?
