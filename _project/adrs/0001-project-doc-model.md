# ADR 0001: Private Project Docs Live Under `_project/`

This ADR records a documentation-topology decision, not product behavior.
Exact product behavior belongs in `specs/`.

## Status

Accepted

## Context

Product truth had drifted across:
- `README.md`
- a legacy `docs/` folder with backlog and architecture notes
- session handoff docs used as living documents

That made it too easy for temporary session notes to become accidental canon.
It also blurred the intended split between:
- private project source that can sync across local/private working copies
- the published repo surface that agents and public consumers actually see

The sibling `projector` project already establishes the target topology:
private project material is synced separately, and the repo carries only the
projection that is worth shipping to agents.

## Decision

Use `_project/` as the private project source for supporting docs, rationale,
research, PRDs, ADRs, and backlog material in local/private working copies,
following the sibling `projector` model. The published repo should carry only
the projected agent-facing subset that is worth shipping, while exact product
behavior stays in `specs/` and other `special`-indexed core repo surfaces.

Canonical files:
- `specs/`
- `_project/PRODUCT.md`
- `_project/BACKLOG.md`

Canonical supporting folders:
- `_project/adrs/`
- `_project/prds/`
- `_project/sprints/`
- `_project/research/`

Additional rules:
- `_project/` is private `projector`-managed source material and should not be assumed to ship in the published repo
- projected agent-facing docs derived from `_project/` must stay syntax-free unless the destination is a real shipped core surface
- `special` syntax such as `@spec`, `@planned`, `@verifies`, `@attests`, `@module`, and `@implements` does not belong in `_project/`
- `AGENTS.md` is process/workflow only, not product truth
- session handoff docs are temporary and must be digested into `_project/`
- supporting design/reference material should live under `_project/research/`, not a separate top-level docs bucket
- PRDs describe the product problem, value, and success shape in non-spec terms
- ADRs explain architecture and implementation rationale
- neither PRDs nor ADRs may act as shadow specs
- future-facing private work stays in `_project/` until it is ready to become a public `@planned` commitment in `specs/`

## Consequences

Benefits:
- one obvious private source for durable project framing and rationale
- less product drift across temporary notes
- clearer separation between private planning, public contract, and projected agent context
- a doc topology that matches the intended `projector` rollout instead of treating projection as an afterthought

Operational implications:
- the published repo should expose only the deliberate projected agent-facing subset rather than assuming `_project/` ships directly
- contributors must keep `_project/` updated whenever private project direction changes
- once future behavior is ready to become a public roadmap commitment, move only the exact claim into `specs/` as `@planned`
