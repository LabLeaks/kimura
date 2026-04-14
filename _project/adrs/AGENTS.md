# ADRs

Store durable architecture and process decisions here.

ADRs are not product specs.

Use ADRs for:
- code and infrastructure decisions
- rejected alternatives and tradeoffs
- architectural rationale behind the chosen implementation
- durable explanation of why a particular technical direction was chosen

Do not let ADRs become shadow specs for user-visible behavior.
If an ADR names exact product behavior or future product rules that matter, port those
claims into `../specs/` and leave the ADR as rationale for one architectural way of
satisfying that contract.
Do not use ADRs as mutable status dashboards for which exact product claims are live or
planned; that state belongs to `../specs/`, with underdefined gaps kept in `../BACKLOG.md`
until they are ready to become precise claims.

Conventions:
- one file per decision
- immutable decision record once accepted
- supersede with a new ADR rather than silently rewriting history

Suggested naming:
- `0001-short-title.md`
- `0002-another-decision.md`
