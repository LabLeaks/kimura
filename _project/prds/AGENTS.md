# PRDs

Store scoped feature or initiative requirement docs here.

PRDs are planning and design inputs, not the canonical product contract.
Any concrete current or future behavior that matters must also exist in `../specs/`
as a live or `@planned` claim.

PRDs should focus on:
- the product problem being solved
- why it is worth solving
- what "solved" looks like in user, operator, or business terms
- scope, constraints, and tradeoffs around the problem

PRDs should not become shadow specs for exact command behavior, exact lifecycle rules,
or exact enforcement semantics. Once that level of behavior is concrete, it belongs in
`../specs/`.

PRDs should also avoid becoming mutable implementation-status dashboards for exact
live versus `@planned` claims. Current status should be read from `mise exec -- special spec`
and `mise exec -- special spec --all`, and any still-underspecified gap should live in
`../BACKLOG.md` instead of being tracked here as pseudo-spec status.

Use this folder when a single slice needs tighter framing than the global spec, for example:
- a self-hosting milestone
- task-home creation/reuse behavior
- task-workspace runtime requirements
- task rollup workflow

PRDs may reference `specs/` informally, but they do not override or replace the canonical claim tree.

Current PRDs:
- `close-contract-review-model.md`
- `git-jj-interop-adoption.md`
- `self-hosting-rollout.md`
- `task-workspace-session-credential.md`
- `task-workspace-runtime.md`
- `task-rollup-workflow.md`
