# Backlog

This is the underspecified queue for `kimura`.

It should preserve work we do not want to forget yet, especially when it is still
too vague to cut cleanly into:
- precise product claims in `specs/`
- architecture slices in `special modules`
- concrete `kimura` tasks in a self-hosted workflow

`_project/inbox/` should drain into this file, `specs/`, PRDs, or `research/`
quickly. The intent is inbox zero, not a second backlog.

It should still be driven primarily by the gap between:
- intended product direction in `_project/PRODUCT.md`
- live supported claims in `mise exec -- special spec`
- planned claims in `mise exec -- special spec --all`

If a future product behavior is clear enough to be stated honestly, put it in the
real spec surface under `specs/` as a local `@planned` claim instead of carrying
it here.

## Operating Rule

For every backlog item:
- decide whether it is primarily:
  - a product/spec gap
  - an architecture gap
  - a quality/process gap
- identify the missing or weak spec surface when the item is product behavior
- promote product behavior into local `@planned` claims as soon as it is specific enough
- add, tighten, or remove proof attachments where the work becomes implemented
- re-run `mise exec -- special lint`
- re-inspect the live tree with `mise exec -- special spec`
- add or extend passing automated coverage
- only remove the backlog item when the target behavior or cleanup has been represented honestly in the right durable home

If a task does not correspond to:
- a missing or weak product claim
- or a real architecture or quality cleanup we expect to revisit

then it probably does not belong in this backlog.

## Current Queue

1. Task/revision packet handoff
   - idea:
     - make the task execution packet for a fresh session explicit rather than relying on the current execution brief alone
     - make failed review or check output produce a structured revision packet for the next attempt
   - why it stays here:
     - the product direction is clear, but the exact packet shape and command surfaces are not
     - it is not yet decided which parts belong on `task start`, `task check`, `task status`, or future TUI surfaces

2. Rollup provenance/readiness UX
   - idea:
     - surface clearer operator-facing readiness and provenance context around rollup selection and outcomes
   - why it stays here:
     - core rollup behavior is already live in `specs/`
     - the remaining UX surface is still too vague to state as exact product claims

3. Task execution history tree and selection UX
   - idea:
     - list and visualize the task's execution tree:
       - current active node
       - mainline `do` chain
       - speculative `try` branches
       - the one redoable undone `do` when present
     - support branch selection and promotion with a clearer history surface than flat try ids alone
     - keep the single-parent tree model so operators can see how they got to the current state
   - why it stays here:
     - the core execution semantics already live in `specs/` as current contract, including logical `do` ids, explicit `try` parent linkage, and the one-slot undone `do` model
     - the actual listing and visualization surface still does not
     - it is still not decided which parts belong on `task show`, dedicated list commands, or future TUI surfaces
     - the exact render/selection UX for the tree still needs product clarification even though the underlying semantics are now fixed

4. `kimura` x `special` task/spec linkage
   - idea:
     - optionally require certain task classes, especially code-touching work, to reference one or more valid `special` spec ids
   - why it stays here:
     - initial planned claims should live in `specs/`, but the exact enforcement surface is still unclear
     - it is not decided whether validation belongs at task create, task start, task accept, or by task type/profile
     - the UX for soft association versus required association is still underdefined

5. Git repo adoption with local `jj` layering
   - idea:
     - make `kimura` usable in an ordinary Git repo while `jj` remains a local augmentation layer and teammates can keep using normal Git branches, PRs, and review flows
   - why it stays here:
     - the exact interop guarantees are still unclear
     - it is not decided which parts should become product contract versus operator guidance
     - the relationship between rollup targets, local bookmarks, and shared Git workflows is still underdefined

6. Test harness policy duplication
   - idea:
     - strip product-policy logic out of `src/cli/tests/common/*` so the harness stops reimplementing task/workspace rules
   - why it stays here:
     - the current helpers still recompute contract digests, rewrite task files, derive JJ state, and bind workspaces
     - this is architecture debt and quality risk, not a new product surface
     - the cleanup needs a deliberate migration toward more setup through production paths

7. Unified write-policy seam
   - idea:
     - collapse the `writes only during active do/try` contract into one clearly owned runtime path instead of splitting it across local execution, execution authorization, and watcher reconciliation
   - why it stays here:
     - the product rule is already clear, but the implementation ownership is still fragmented
     - this is primarily architecture and maintainability work, not a missing product contract

8. Shared model and read-model coupling reduction
   - idea:
     - keep shrinking `model.rs` and narrow renderer inputs toward owned read models instead of storage-shaped bags
   - why it stays here:
     - recent work improved task-view rendering, but `model.rs` is still a hotspot and some shared shape coupling remains
     - this is ongoing architecture quality work rather than a single new spec slice

9. `kimura` code-quality review automation adapted from `special`
   - idea:
     - steal or adapt the useful automated implementation-quality review tooling and workflow ideas from `special` into `kimura`
     - add a local-only Codex/Spark implementation-quality review flow for prerelease/code-quality auditing:
       - diff-scoped by default against the latest semver tag
       - `--fast` / default / `--smart` model selection
       - syntax-aware local snippet extraction
       - chunked warn-only structured output
       - runner warnings when context must be skipped or degraded
       - explicitly separate from product/spec/architecture review
   - why it stays here:
     - most of the review wrapper is now live, but follow-on quality-process work still exists around how release prep should consume the manual review output
     - the remaining work is quality-tooling and release-process design, not current product behavior

## Not The Backlog

These do not belong here:
- broad research themes with no likely follow-on action
- already implemented and honestly covered surfaces
- historical notes with no current decision value
- vague cleanup with no plausible owner or next shaping step
