# Git and JJ Interop Adoption

## Problem

`kimura` is much more valuable if it can be adopted inside an ordinary Git repo
without forcing a whole team to switch workflows at once.

Today the product direction is clearly `jj`-native, but the exact interop story is
not yet explicit enough. Without that framing, it is easy to drift toward a local
workflow that feels good for one user while becoming awkward or surprising for a
mixed Git and `jj` team.

## Goal

Make `kimura` feel like a local task-and-history superpower layered onto a normal
Git project, not like a parallel VCS that requires team-wide migration before it
becomes useful.

## Solved Looks Like

This problem is solved when:
- one contributor can use `kimura` and `jj` locally in a normal Git repo
- teammates who use plain Git can still consume ordinary branches, commits, and PRs
- local `kimura` operational state remains local and ignorable
- the path from local task work to shared remote collaboration stays understandable
- adopting `kimura` does not imply adopting a new server, remote metadata layer, or
  mandatory team-wide workflow change

## Scope

This PRD is about product positioning and adoption constraints, not exact command or
bookmark behavior.

Questions that still need later specification work include:
- which remote-side guarantees `kimura` should make explicitly
- how local rollup/integration targets should map onto common Git branch or bookmark flows
- where `jj` interop stops and `kimura` product guarantees begin
- which local-only state and quality gates should be required before shared release or PR actions

## Non-Goals

This document does not define:
- exact bookmark or branch naming rules
- exact push, publish, or release procedures
- exact `jj` graph shapes
- exact remote interop guarantees

Those belong in `specs/` only once the behavior is concrete enough to state honestly.
