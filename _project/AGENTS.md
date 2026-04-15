# Project Docs

`_project/` is the private source for supporting project docs, rationale, research, and planning material.

Core files:
- `../specs/`
- `PRODUCT.md`
- `BACKLOG.md`

Supporting folders:
- `adrs/`
- `inbox/`
- `prds/`
- `sprints/`
- `research/`

Rules:
- Canonical product claims live under `../specs/` in `special` format.
- `_project/` follows the sibling `projector` model: it is private synced source material in local/private working copies and should not be assumed to ship in the published repo.
- Any projected agent-facing docs derived from `_project/` must stay syntax-free unless the destination is a real core repo surface that `special` indexes.
- `_project/` should not carry a second behavioral contract beside `../specs/`.
- `_project/` must not contain `special` syntax tags such as `@spec`, `@planned`, `@verifies`, `@module`, or related directives.
- PRDs should describe the problem, value, scope, and success shape in non-spec terms.
- ADRs should explain architecture and implementation decisions, not define product behavior.
- PRDs and ADRs should not become hand-maintained status ledgers for which exact `../specs/` claims are currently live or planned; keep underdefined gaps in `BACKLOG.md` until they are ready for `../specs/`.
- If either PRDs or ADRs accumulate concrete behavioral rules, move those rules into `../specs/`.
- Future-facing private work should stay here until it is ready to become a public `@planned` commitment in `../specs/`.
- Once future behavior is ready to publish as roadmap/contract, move only the exact commitment into `../specs/` and leave rationale or private context here.
- `inbox/` is temporary intake only and should be processed toward inbox zero quickly.
- Process inbox items into one or more of:
  - PRDs
  - local `@planned` specs
  - backlog items
  - explicit research findings under `research/`
- Session handoff docs are temporary and must be digested here promptly.
- `_project/` should skew toward product why, research, and transition material rather than long-term sprint/task tracking.
- Supporting design/reference material and detailed implementation notes should live under `research/`.
