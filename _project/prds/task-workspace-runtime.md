# PRD: Task Workspace Runtime

This is a planning/design document, not the canonical product contract.
Concrete behavior from this PRD must also exist in `../../specs/` as live or
`@planned` claims.

## Status

Draft, active research and design target

## Problem

Directory-based `jj` workspaces alone are not enough for the `kimura` task UX.

The problem is not merely "make another workspace directory." The harder problem
is making it natural for humans and agents to keep operating in the right task
workspace instead of drifting back into the repo root or the wrong task.

## Why It Matters

This is worth solving because task correctness depends on execution happening in
the right place with the right lifecycle authority.

If that boundary remains vague:
- humans and agents can work against the wrong task by accident
- watcher enforcement becomes harder to reason about
- self-hosting remains fragile because the product depends too much on memory
  and discipline

## What "Solved" Looks Like

In user and operator terms, this area feels solved when:
- starting a task lands work into an obvious task-specific workspace path
- humans and agents experience the same task-local project view
- parallel task sessions feel predictable rather than spooky
- working in the wrong task workspace becomes unusual and quickly corrected
- the product still feels close enough to normal development flow to use every
  day

## Design Space

Important design questions remain around:
- how task-workspace paths are surfaced and routed
- how launcher or harness integration keeps agents in the correct workspace
- how authorization and rollback interact with task-local lifecycle
- how much supporting filesystem friction is useful without pretending it is the
  real trust boundary

## Notes

- The current shipped and planned behavior for this area belongs in
  `../../specs/`.
- This document should stay focused on the problem, the value, and the success
  shape rather than exact lifecycle rules.
