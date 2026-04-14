# Project Docs

`_project/` is the home for supporting project docs, rationale, research, and planning material.

Core files:
- `../specs/`
- `PRODUCT.md`
- `BACKLOG.md`

Supporting folders:
- `adrs/`
- `prds/`
- `sprints/`
- `research/`

Rules:
- Canonical product claims live under `../specs/` in `special` format.
- `_project/` should not carry a second behavioral contract beside `../specs/`.
- PRDs should describe the problem, value, scope, and success shape in non-spec terms.
- ADRs should explain architecture and implementation decisions, not define product behavior.
- PRDs and ADRs should not become hand-maintained status ledgers for which exact `../specs/` claims are currently live or planned; keep underdefined gaps in `BACKLOG.md` until they are ready for `../specs/`.
- If either PRDs or ADRs accumulate concrete behavioral rules, move those rules into `../specs/`.
- Groomed future product behavior should move into `../specs/` as `@planned` claims rather than staying as prose here.
- Session handoff docs are temporary and must be digested here promptly.
- `_project/` should skew toward product why, research, and transition material rather than long-term sprint/task tracking.
- Supporting design/reference material and detailed implementation notes should live under `research/`.
