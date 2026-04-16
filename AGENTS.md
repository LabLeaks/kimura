# AGENTS

## Repo Scope

- Treat this repository as the only source of truth for `kimura`.
- Do not work through adopter-repo symlinks or projected mounts.

## Tooling

- Use the repo's declared tool manager.
- In sandboxed Codex runs, prefer `MISE_CACHE_DIR=/tmp/kimura-mise-cache mise exec ...` so `mise` does not spam unwritable-cache warnings from `~/Library/Caches`.
- For Rust commands, prefer `mise exec rust@stable -- cargo ...`.
- Prefer `rg` for search.
- Prefer `jj` for local VCS inspection and checkpoints in this repo.
- Keep Git compatibility, but do not default back to Git for ordinary local workflow unless a task specifically requires it.

## Documentation Workflow

- Treat `specs/` as the canonical home for the live product contract.
- Treat `specs/` as the only canonical home for exact product behavior, including both live and `@planned` claims.
- Treat `_project/` as the private source for living project docs in local/private working copies:
  - `_project/PRODUCT.md`
  - `_project/BACKLOG.md`
  - `_project/adrs/`
  - `_project/prds/`
  - `_project/sprints/`
  - `_project/research/`
- Treat `_project/` primarily as the home for product rationale, research, ADRs, PRD material, and other supporting private project context rather than the canonical task/spec store.
- Treat the published/shipped repo as a `projector`-style projection of that private project source rather than a guarantee that `_project/` itself is present.
- Keep any projected agent-facing docs syntax-free unless the destination is a real shipped core surface such as `specs/`, `src/`, `tests/`, or `scripts/`.
- Keep a hard line between product framing docs and product contract:
  - `specs/` owns the exact solution contract.
  - PRDs own the product problem, why it matters, what "solved" looks like in user/business terms, and other pre-contract framing.
  - ADRs own code/infrastructure decision records, tradeoffs, and architectural rationale behind the chosen implementation.
- Do not let PRDs or ADRs act as shadow specs.
- Do not let PRDs or ADRs become hand-maintained status ledgers for which exact `specs/` claims are live or planned; derive current implementation status from `mise exec -- special specs --current` and `mise exec -- special specs --planned` instead, and keep underdefined gaps in `_project/BACKLOG.md` until they are ready to become precise `@planned` claims.
- If a PRD or ADR contains a concrete behavioral claim that matters, port that claim into `specs/` as a live or `@planned` claim and then demote the doc back to framing or rationale.
- Keep future-facing private work in `_project/` until it is ready to become a public `@planned` commitment in `specs/`.
- Do not put `special` syntax tags in `_project/`; move exact live or planned commitments into the shipped core repo surfaces that `special` indexes.
- Keep permanent product truth out of session handoff docs.
- Use session handoff docs only for temporary session context, open loops, and transfer notes that have not yet been digested into `_project/`.
- When product direction, architecture, or process changes, update the relevant `_project/` docs in the same slice.
- Keep supporting design/reference material, implementation notes, and detailed audits under `_project/research/`.

## Engineering Workflow

- Before implementing, identify the exact spec surface being changed.
- Assign or reuse explicit spec IDs under `specs/` for any touched product surface.
- Put canonical claims in `specs/` using `@group`, `@spec`, and local `@planned` markers only where needed.
- Attach executable proof to honest command-boundary tests and scripts using `@verifies` or `@attests`.
- Materialize and inspect the live contract with `mise exec -- special specs --current`.
- Use bare `mise exec -- special specs` only when you intentionally want the mixed current-plus-planned view, use `mise exec -- special specs --planned` for planned work, and use `mise exec -- special lint` for structural checks.
- Materialize and inspect the architecture overlay with `mise exec -- special arch`.
- Put concrete groomed future product behavior in `specs/` as `@planned` claims rather than leaving it in `_project/BACKLOG.md`.
- Treat `_project/BACKLOG.md` as an underspecified queue for work that is not yet ready to become a precise `@planned` product claim.
- After implementing, explicitly verify the touched behavior against the spec and call out any remaining gaps.
- Build toward full behavioral spec coverage in automated tests, not just spot coverage for recent changes.
- Add or extend automated coverage for the touched contract; do not rely only on happy-path manual smoke checks.
- Prefer tests written against the behavioral contract and externally visible outcomes rather than implementation details.
- Only couple tests to implementation details in rare cases where an implementation quirk is itself the behavior that must be locked down.
- It is valid to keep implementation-detail or invariant tests without `@verifies` when they do not prove a product contract directly.
- New or materially changed normative behavior should not land without corresponding claim updates and honest proof attachments.
- Close out subagents when their scoped work is complete unless the user explicitly says the task is long-running and multi-step.
- Before treating work as accepted, run at least `mise exec -- special lint` plus the relevant Rust verification command (`mise exec rust@stable -- cargo check`, targeted tests, or stronger when warranted), update docs if needed, and checkpoint in VCS.
- When checkpointing locally, prefer `jj` operations unless the work specifically needs a Git commit or Git-only integration step.
- Use both external review paths when doing quality sweeps on `kimura` itself:
  - the native Codex path via a clean external review command against the current worktree, typically `codex exec review --uncommitted --ignore-user-config --ignore-rules --ephemeral`
  - the checked-in local wrapper at `python3 scripts/review-rust-release-style.py --full` for the warn-only structured release-style review
- Treat those two review paths as complementary signals rather than assuming either one is the only external review surface.
- Prefer the native Codex review for semantic workflow, authority, and security bugs in the actual changed behavior.
- Prefer `review-rust-release-style.py` for exhaustive zero-debt robustness, maintainability, and edge-case hygiene.
- Do not treat a clean result from either review path as sufficient on its own for large or security-sensitive changes; run both unless the task is explicitly scoped smaller.
- When using the clean external Codex command, ignore ambient user/global Codex config but still make the relevant repo guidance (`AGENTS.md`, touched `specs/`, and any necessary module context) available explicitly so the review does not drift into context-free false positives.

## Code Style And Rules

- Keep command parsing/validation separate from domain logic.
- Keep result rendering focused on user-facing outcomes, not bespoke argument plumbing.
- Keep output and side-effect orchestration at the edge; do not spread presentation logic through workflow code.
- Prefer small, composable domain helpers over monolithic command handlers.
