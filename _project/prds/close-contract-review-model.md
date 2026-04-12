# PRD: Acceptance Contract And Review Model

This is a planning/history document, not the canonical product contract.
Concrete current or future behavior for this surface must also exist in
`../../specs/` as live or `@planned` claims.

## Status

Historical planning input for the current acceptance/review model

## Problem

Early `kimura` language blurred together several different jobs:
- programmatic checks
- human or agent review
- privileged signed approval
- final task acceptance

That made the workflow hard to explain and easy to misuse.
It also left too much ambiguity around who could change the meaning of a task
after work had already started.

## Why It Matters

This surface is worth solving because acceptance is where task discipline either
becomes trustworthy or collapses into memory and convention.

If the model stays blurry:
- users cannot tell what "done" actually means
- agents can appear to satisfy review requirements without a trustworthy
  approval boundary
- task history becomes less honest when the contract can drift underneath the
  work that was performed

## What "Solved" Looks Like

In user and operator terms, this area feels solved when:
- there is a clear difference between machine-run checks, review preparation,
  privileged approval, and final acceptance
- users can understand why a task is blocked without reverse-engineering the
  implementation
- required review cannot be silently bypassed by mutating task state
- failed review produces reusable feedback instead of a dead end
- privileged approval stays meaningfully separate from ordinary execution

## Notes

- The current shipped solution contract for this area lives in `../../specs/`.
- This document remains useful as historical framing for why that split exists
  and what problem it was trying to solve.
