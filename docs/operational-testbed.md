# kimura Operational Testbed

This is supporting operational guidance.

Canonical living product truth lives in:
- `../_project/PRODUCT.md`
- `../specs/`

## Purpose

An adopter repo is not the right place to discover basic `kimura` operational mistakes for the first
time.

So `kimura` needs a separate testbed repo for:
- watcher enforcement rehearsal
- stop-guard failure-path testing
- reviewer/signoff-path rehearsal
- self-hosting and agent-flow experiments
- destructive or noisy operational checks that should not run first against product work

The testbed is not a product demo.
It is an operational proving ground for the workflow itself.

## Role split

Use two repo roles:

### 1. Testbed repo

This is the low-risk operational sandbox.

Use it to:
- activate the watcher first
- verify off-task edits are actually reverted
- verify task create/start/accept behavior end to end
- verify review packet and signoff artifact handling
- test rough edges in agent prompts, wrappers, and hook config

### 2. Adopter repo

This is a real working repo that consumes `kimura`.

Use it to:
- validate that the workflow is practical under real product pressure
- validate repo-specific config shape
- validate that task context actually improves implementation quality
- validate that enforcement boundaries feel correct for a serious codebase

For now:
- treat adopter repos as downstream consumers, not as the `kimura` source workspace

## Required rule

Before turning on stricter repo-local enforcement in an important adopter repo:
- the same flow should be rehearsed in the testbed repo first

That includes at least:
- active watcher start
- stop-guard success path
- stop-guard failure path
- task create/start/accept path
- check/review/signoff accept path when relevant
- numeric task/try identity flow:
  - task file `.kimura/tasks/1.toml`
  - archived try metadata in task `1`'s `archived_tries` history
  - promotion via `kimura do --try 1`

## What the testbed should contain

Keep it intentionally small:
- a tiny repo with a few protected paths
- a few unprotected/generated paths
- sample `.kimura.toml`
- sample tasks
- sample watcher/bootstrap config
- one or two deterministic check commands

It should be easy to reset, easy to diff, and safe to break.

## Optional Codex requirement

If a repo uses Codex bootstrap hooks, their validation should not treat `codex exec` as the authoritative rehearsal path.

Reason:
- `Stop` enforcement is a turn-bound behavior
- `codex exec` is a one-shot non-interactive path and is not a reliable proxy for interactive turn lifecycle
- the `subagent-signals` testbed established the right pattern for turn-bound Codex behavior:
  - launch a real `codex app-server`
  - connect the interactive Codex client through `--remote`
  - if runtime identity or event capture matters, place a local websocket proxy in the middle and record the owning connection's traffic

For `kimura`, that means:
- use an interactive remote Codex session for live bootstrap-hook rehearsal
- prefer a proxied remote setup when we need durable evidence of turn boundaries, session state, or hook-relevant events
- treat `codex exec` as a secondary probe only, not proof that `Stop` works or does not work

Phase-1 implementation note:
- `../scripts/interactive_remote_harness.py` is the first real launcher for this path
- it starts a real `codex app-server`, records a local session, and prints the exact `codex --remote ...` command to run

## What should not depend on the testbed

The testbed does not replace adopter validation.

It should not become:
- the only place workflow behavior is evaluated
- a substitute for real repo ergonomics
- a place where repo-specific product rules are hardcoded

The point is:
- prove operational behavior in the testbed
- then validate practical fit in real adopter repos

## Current status

The first live rehearsal is now done:
1. the dedicated `kimura-testbed` repo was bootstrapped through `kimura init`
2. detached `kimura watch start` was exercised there from a normal shell flow
3. a protected off-task edit under `apps/demo/README.md` was reverted and recorded in watcher runtime state

Immediate implication:
1. watcher startup is no longer the open question
2. the next enforcement gap is the fuller task-workspace session-credential model, including single-lease semantics, pause/resume behavior, and workspace friction outside open `do` / `try`
3. adopter repos should still treat the testbed as the first place to rehearse stricter flows
