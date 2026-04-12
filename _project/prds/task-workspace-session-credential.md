# PRD: Task Workspace Session Credential

This is a planning/design document, not the canonical product contract.
Concrete behavior from this PRD must also exist in `../../specs/` as live or
`@planned` claims.

## Status

Draft, active design target

## Problem

The current lease model is too weak for the intended task-workspace model.

`kimura` still needs a clean answer for how normal task-local lifecycle control
becomes available to the right human or agent session without turning that flow
into manual token handling or collapsing it into the privileged review-signing
path.

## Why It Matters

This is worth solving because it is the bridge between:
- "a task has a workspace"
- and "the right session can actually operate there safely and predictably"

If this stays underspecified:
- `do` / `try` / `done` feel brittle
- watcher authorization is harder to explain and trust
- recovery and self-hosting remain awkward

## What "Solved" Looks Like

In user and operator terms, this area feels solved when:
- normal task-local lifecycle commands just work in the correct task workspace
- humans and agents do not have to manually paste secrets on each command
- privileged review approval remains clearly separate from ordinary task work
- losing or rotating normal task-session authority does not strand the task
- multi-session behavior is understandable enough to operate under pressure

## Design Space

Important questions still include:
- how session authority is represented and injected
- how it binds to one task workspace instead of floating
- how delegated or helper-agent use should work
- how abandoned sessions are repaired or replaced

## Notes

- The current shipped and planned behavior for this area belongs in
  `../../specs/`.
- This document should stay focused on the problem, value, and desired operating
  outcome rather than exact credential mechanics.
