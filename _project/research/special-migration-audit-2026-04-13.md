# Special Migration Audit - 2026-04-13

This note records the first in-place migration findings while adopting
`special` and renaming the product to `kimura`.

## Live State

- Canonical product claims now materialize from `specs/`.
- Existing command-boundary test files in `src/cli/tests/` now attach to those
  claims with `@verifies`.
- `mise exec -- special lint` is clean.
- The repo, CLI, docs, config paths, and repo-local state directory now use the
  `kimura` name and `.kimura` / `.kimura.toml` storage surface.
- `mise exec rust@stable -- cargo test` passed after the rename and after the
  first proof-tightening pass.
- A second GPT-5.4 subagent verification cycle closed the remaining weak live
  proofs in review and watch rendering.

## Audit Findings

1. The current repo had large structural drift before this slice.
   - `_project/SPEC.md` and `_project/ACTIVE_SPEC.md` still described the old extracted-spec workflow.
   - `special.toml` existed, but the repo did not yet use a real `special` claim tree.

2. The new tree is structurally coherent and the honesty audit was better than expected.
   - Subagent-assisted claim review found the current proof set was mostly honest at the command boundary.
   - The first audit pass surfaced a small number of weak proofs rather than widespread false attachments.
   - The weak proofs found in init reuse/adoption, local do/done, task signoff rejection, and authorized watch flow were tightened immediately in tests.
   - A follow-up GPT-5.4 pass found two remaining weak verifies in `task review` and `watch remove` rendering; both were tightened in tests and rechecked cleanly.
   - Any implementation-detail tests that do not prove a user-facing contract should still be detached rather than stretched to fit.

3. There are known direct-proof gaps from the previous spec inventory.
   - `LIFECYCLE.TASK_START` still lacks direct proof for the full execution brief payload.
   - `RETRIEVAL` still covers only the currently emitted anchors.
   - `WATCH` still lacks pause/resume, single-holder, and permission-friction coverage.
   - `REVIEW` still depends on external signer-policy boundaries that the local CLI does not intrinsically prove.

4. There are known declaration gaps in the current product tree.
   - The template surface is now declared and directly verified.
   - `template list` still appears to have no direct product claim or proof.

5. The rename to `kimura` is now functionally in place.
   - The CLI, docs, repo-local paths, plugin manifest, examples, and tracked filenames now use `kimura`.
   - The live repo-state directory has been moved from `.tjj/` to `.kimura/`.
   - Remaining rename work should be treated as compatibility cleanup if any residual `tjj` surface is discovered later.

## Immediate Follow-On

1. Add missing claims for the template surface or leave it explicitly outside the contract until it is ready.
2. Move groomed future behavior into `@planned` claims instead of carrying it as backlog prose.
3. Tighten the spec around task-start, retrieval, watch lifecycle, and review-policy boundaries.
4. Continue skeptical claim review whenever new `@verifies` attachments land, and detach anything that only proves implementation detail.

## Second Verification Cycle

- Scope:
  - Re-ran `mise exec -- special lint`
  - Re-ran `mise exec -- special spec --all`
  - Re-ran targeted Rust suites for the only weak live claims:
    - `mise exec rust@stable -- cargo test --test watch`
    - `mise exec rust@stable -- cargo test --test review_signoff`
- Subagent outcome:
  - Bootstrap/tasks/template slice: `20 PASS / 0 WEAK / 0 FAIL`
  - Local/retrieval/watch slice: `12 PASS / 1 WEAK / 0 FAIL` before tightening
  - Acceptance/review/rollup slice: `18 PASS / 1 WEAK / 0 FAIL` before tightening
- Tightened verifies:
  - [src/cli/tests/watch.rs](/Users/gk/work/lableaks/projects/tjj/src/cli/tests/watch.rs:205) now asserts the explicit empty-scope render `- (none)` after `watch remove`.
  - [src/cli/tests/review_signoff.rs](/Users/gk/work/lableaks/projects/tjj/src/cli/tests/review_signoff.rs:35) now asserts `task review` leaves the task in `planned` status.
- Result:
  - Final live-claim verification for this cycle is effectively `50 PASS / 0 WEAK / 0 FAIL` across the audited live slices.
