# ADR 0001: Canonical Project Documentation Lives Under `_project/`

## Status

Accepted

## Context

Product truth had drifted across:
- `README.md`
- `docs/backlog.md`
- architecture/spec notes under `docs/`
- session handoff docs used as living documents

That made it too easy for temporary session notes to become accidental canon.

## Decision

Use `_project/` as the canonical home for living project truth.

Canonical files:
- `_project/PRODUCT.md`
- `_project/SPEC.md`
- `_project/BACKLOG.md`

Canonical supporting folders:
- `_project/adrs/`
- `_project/prds/`
- `_project/sprints/`
- `_project/research/`

Additional rules:
- `AGENTS.md` is process/workflow only, not product truth
- session handoff docs are temporary and must be digested into `_project/`
- `docs/` is supporting design/reference material, not the canonical source for backlog/spec/product goals

## Consequences

Benefits:
- one obvious home for durable project truth
- less product drift across temporary notes
- clearer separation between process, product, research, and session residue

Costs:
- some existing docs now need migration or pointer cleanup
- contributors must keep `_project/` updated whenever product direction changes
