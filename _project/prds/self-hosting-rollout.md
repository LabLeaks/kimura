# Self-Hosting Rollout

## Problem

`kimura` is close enough to self-host that it is tempting to switch over early, but
the current codebase has accumulated a large migration tranche:
- special-spec adoption
- rename fallout
- lease/session model changes
- clone/repair workflow changes
- major test-suite restructuring

That makes the repo green but still somewhat fragile internally.

If we start serious self-hosting too early, we risk:
- normalizing poor internal seams
- hiding architectural debt behind passing tests
- forcing dogfood-critical features into already-dense modules
- making later cleanup more expensive and more behaviorally risky

## Goal

Adopt `kimura` for real dogfooding only after:
- the current foundation is cleaned up enough to extend safely
- the missing self-hosting-critical behaviors are actually present
- a broader architectural pass can be done against the complete workflow rather than a guessed one

## Solved Looks Like

This rollout is successful when:
- the current migration checkpoint has a focused quality and craft pass
- the remaining dogfood-critical product gaps are completed on top of cleaner seams
- a later architectural overhaul is informed by the now-complete self-hosting workflow
- only then does serious self-hosting become the expected operating model

## Rollout Order

1. Clean and stabilize the current foundation.
   This is a code-quality and craft pass, not a behavior-expansion pass.

2. Finish the remaining dogfood-critical features.
   These are the missing capabilities that block serious self-hosting, not general cleanup.

3. Perform a broader architectural overhaul.
   This should happen after the dogfood-critical behavior is known, so the overhaul can target the actual complete workflow.

4. Ship and rely on real dogfooding.
   At this point `kimura` can become the serious default operating model rather than an experimental substrate.

## Why This Order

Cleaning first avoids stacking more state-machine and authority complexity onto already-dense internals.

Finishing dogfood-critical features before the broader overhaul ensures the later architectural pass is driven by the real workflow, not speculation.

Deferring serious dogfood until after both steps avoids adopting a system that is functionally green but still too fragile internally.

## Non-Goals

This document does not define:
- exact command behavior
- exact spec ids or proof attachments
- exact implementation decomposition

Those belong in `specs/` and the codebase, not here.
