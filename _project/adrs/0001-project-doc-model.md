# ADR 0001: Canonical Project Documentation Lives Under `_project/`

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

## Decision

Use `_project/` as the canonical home for supporting project docs, rationale,
research, PRDs, ADRs, and backlog material, while keeping exact product
behavior in `specs/`.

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
- `AGENTS.md` is process/workflow only, not product truth
- session handoff docs are temporary and must be digested into `_project/`
- supporting design/reference material should live under `_project/research/`, not a separate top-level docs bucket
- PRDs describe the product problem, value, and success shape in non-spec terms
- ADRs explain architecture and implementation rationale
- neither PRDs nor ADRs may act as shadow specs

## Consequences

Benefits:
- one obvious home for durable project truth
- less product drift across temporary notes
- clearer separation between process, product, research, and session residue

Costs:
- some existing docs now need migration or pointer cleanup
- contributors must keep `_project/` updated whenever product direction changes
