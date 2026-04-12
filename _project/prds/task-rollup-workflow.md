# PRD: Task Rollup Workflow

This is a planning/design document, not the canonical product contract.
Concrete current or future behavior for rollup must also exist in `../../specs/`
as live or `@planned` claims.

## Status

Historical planning input for the first rollup slice

## Problem

`kimura` has a task-first execution model, but without a task-first integration
step users still have to drop to raw `jj` graph reasoning when trying to fold
finished work back together.

That breaks the product story at exactly the point where users expect the task
model to continue helping them.

## Why It Matters

Rollup is worth solving because integration is where task trees become real
workflow rather than just labeling.

If this stays weak:
- users have to translate back into raw graph mechanics too early
- provenance gets harder to preserve cleanly
- parent/child task discipline feels disconnected from actual integration work

## What "Solved" Looks Like

In user terms, rollup feels solved when:
- finished task work can be integrated in a task-shaped way rather than only by
  reasoning about low-level VCS state
- the resulting local line is cleaner and easier to continue from
- provenance for what got incorporated remains understandable afterward
- remote publication remains a separate concern instead of being smuggled into
  local integration

## Notes

- The current shipped and planned rollup behavior belongs in `../../specs/`.
- This document remains as framing for why rollup matters and what user outcome
  it is supposed to improve.
