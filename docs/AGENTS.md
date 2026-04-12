# kimura Docs

Canonical product behavior now lives under:
- `../specs/`

Supporting project framing and backlog live under:
- `../specs/`
- `../_project/PRODUCT.md`
- `../_project/BACKLOG.md`

Live product claims are materialized only from `../specs/` with `mise exec -- special spec`.

If anything in `docs/` disagrees with `specs/`, `specs/` wins.
Supporting docs in this folder may be:
- current supporting reference
- temporary handoff/context
- historical audit material retained for implementation context

Supporting docs in this folder:
- `architecture.md`
- `schemas.md`
- `reviewer-signing.md`
- `hook-model.md`
- `interactive-remote-harness.md`
- `session-handoff-2026-04-10.md`

Notes:
- `session-handoff-2026-04-10.md` is temporary session context, not canonical product truth
- `backlog.md` is retained only as a legacy bridge and should not be treated as the canonical backlog
- older `jj-*` audit notes are supporting or historical reference, not the current product contract

Keep the plugin root small:
- top-level `README.md` for overview
- `.codex-plugin/` for manifest
- `docs/` for design/reference material
- `examples/` for concrete samples
- `hooks/`, `scripts/`, `skills/` for implementation
