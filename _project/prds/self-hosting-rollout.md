# Self-Hosting Rollout

## Problem

`kimura` is close enough to self-host that it is tempting to switch over early, but
the current codebase has accumulated a large migration tranche:
- special-spec adoption
- rename fallout
- lease/session model changes
- fork/recovery workflow changes
- major test-suite restructuring

That makes the repo green but still somewhat fragile internally.

If we start serious self-hosting too early, we risk:
- normalizing poor internal seams
- hiding architectural debt behind passing tests
- forcing dogfood-critical features into already-dense modules
- making later cleanup more expensive and more behaviorally risky

## Goal

Adopt `kimura` for real dogfooding only after:
- the missing self-hosting-critical behaviors are actually present
- the shipped contract has been re-audited claim by claim
- a broader architectural pass can be done against the now-complete workflow rather than a guessed one
- a final code-quality audit has been run against the architecture we actually intend to ship

## Solved Looks Like

This rollout is successful when:
- the remaining dogfood-critical product gaps are completed
- the live `special` contract has been audited spec by spec against the implementation
- a later architectural overhaul is informed by the now-complete self-hosting workflow
- a final code-quality audit has been run using the local Codex-based quality pattern proven in `special`
- only then does `kimura` cut `0.1.0` and become the serious self-hosting operating model

## Rollout Order

1. Finish the remaining dogfood-critical features.
   This is the feature-completion pass required to make serious self-hosting plausible at all.

2. Run a spec-by-spec audit.
   Re-validate each live claim against the implementation and each `@verifies` attachment for honesty and scope.

3. Perform a broader architectural pass.
   This should happen after the dogfood-critical behavior is known, so the overhaul can target the actual complete workflow.
   The intended target is not a universal state-machine rewrite. It is a hybrid:
   - explicit state-machine cores for:
     - workspace lifecycle
     - local execution
     - acceptance
     - recovery
   - bounded-domain glue for:
     - task contract
     - task graph
     - rollup
     - JJ/Git substrate
     - rendering and command routing
   The first implementation focus inside this phase should be extracting `workspace_lifecycle`
   and `local_execution`, then shrinking watcher into a consumer of those cores.

4. Run a final code-quality audit.
   Use the principles from the Codex-based automated quality system proven in the sibling `special` repo as the final local quality backstop before release.

5. Release `0.1.0` and begin serious self-hosting.
   At this point `kimura` can become the serious default operating model rather than an experimental substrate.

## Self-Hosting Gate Categories

This PRD intentionally does not maintain a hand-curated list of exact live or
`@planned` claims. That status belongs to `specs/` and should be inspected through:
- `mise exec -- special spec`
- `mise exec -- special spec --all`

At the product-framing level, serious self-hosting is still gated by a few broad
categories:
- task-workspace path clarity for humans and agents
- explicit signed state-transition authority
- strong local retrieval/context emission during execution
- a real trust split between ordinary coding authority and privileged approval
- complete continuation and recovery semantics for lost authority, cloning, and handoff
- explicit negative boundaries on what human-only recovery may not do

## Important Quality Backstop Before `0.1.0`

`kimura` should import the local release-review quality backstop pattern from the sibling `special` repo before serious self-hosting.

That pattern matters because it catches quality regressions outside clippy's scope and creates an explicit local pre-release review gate without pushing Codex review into CI.

The `special` implementation currently provides:
- a checked-in quality spec surface for the release review
- a checked-in local Codex release-review script with structured JSON output
- pinned model selection modes
- read-only sandboxing and no-web review
- diff-scoped review by default against the latest semver tag
- warn-only review findings
- runner warnings when chunk context must be skipped or degraded
- an explicit manual-only boundary so the local Codex review is not wired into CI or release publication

For `kimura`, this should be treated as a pre-`0.1.0` gate even though it is implementation-quality machinery rather than end-user product behavior.

The current recommendation is to copy the `special` implementation directly first, then extract a shared utility later if the pattern stabilizes across repos.

## Why This Order

Finishing the product-critical features first avoids over-optimizing the wrong architecture before the real workflow is present.

Running a spec-by-spec audit before the architecture pass prevents us from overhauling around dishonest or stale assumptions.

Doing the architecture pass after feature completion ensures the design work is driven by the real workflow, not speculation.

Running a final code-quality audit after the architecture pass catches craft and reviewability issues in the actual release candidate shape instead of an earlier transient structure.

Deferring `0.1.0` and serious dogfooding until after all four steps avoids adopting a system that is functionally green but still insufficiently proven or too fragile internally.

## Non-Goals

This document does not define:
- exact command behavior
- exact spec ids or proof attachments
- exact implementation decomposition beyond the accepted architectural direction recorded in:
  - `../adrs/0002-runtime-state-machine-hybrid.md`

Those belong in `specs/` and the codebase, not here.
