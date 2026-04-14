# Backlog

This is the underspecified implementation queue for `kimura`.

It should be driven primarily by the gap between:
- intended product direction in `_project/PRODUCT.md`
- live supported claims in `mise exec -- special spec`
- planned claims in `mise exec -- special spec --all`

If a future behavior is clear enough to be stated honestly, put it in `specs/`
as an `@planned` claim instead of carrying it here.

## Operating Rule

For every backlog item:
- identify the missing or weak spec surface
- promote it into `@planned` as soon as the product behavior is specific enough
- add, tighten, or remove proof attachments where the work becomes implemented
- re-run `mise exec -- special lint`
- re-inspect the live tree with `mise exec -- special spec`
- add or extend passing automated coverage
- only remove the backlog item when the target behavior is represented honestly in the live `special spec` view

If a task does not correspond to:
- a product claim that is missing from `specs/`
- or a live claim whose attached proof is weak, missing, or dishonest

then it probably does not belong in this backlog.

## Current Queue

1. `TASK_WORKSPACE`
   - gaps:
     - explicit task-workspace path shape is still design work rather than implemented contract
     - session-credential injection, delegation, recovery, and launcher/harness routing are not yet fully specified as implementable slices
     - self-hosting/testbed readiness still depends on narrowing the task-workspace path and credential model into smaller shippable claims

2. `LIFECYCLE.ROLLUP`
   - gaps:
     - fuller edge coverage is still missing
     - remaining rollup provenance/readiness UX still needs explicit coverage where added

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
     - the core execution semantics now live in `specs/` as `@planned`, including logical `do` ids, explicit `try` parent linkage, and the one-slot undone `do` model, but the actual listing and visualization surface is still not
     - it is still not decided which parts belong on `task show`, dedicated list commands, or future TUI surfaces
     - the exact render/selection UX for the tree still needs product clarification even though the underlying semantics are now fixed

4. `kimura` x `special` task/spec linkage
   - idea:
     - optionally require certain task classes, especially code-touching work, to reference one or more valid `special` spec ids
   - why it stays here:
     - the exact enforcement surface is still unclear
     - it is not decided whether validation belongs at task create, task start, task accept, or by task type/profile
     - the UX for soft association versus required association is still underdefined

5. Git repo adoption with local `jj` layering
   - idea:
     - make `kimura` usable in an ordinary Git repo while `jj` remains a local augmentation layer and teammates can keep using normal Git branches, PRs, and review flows
   - why it stays here:
     - the exact interop guarantees are still unclear
     - it is not decided which parts should become product contract versus operator guidance
     - the relationship between rollup targets, local bookmarks, and shared Git workflows is still underdefined

## Not The Backlog

These do not belong here unless they map back to an explicit target-spec gap:
- broad research themes with no immediate spec/test consequence
- already implemented and fully covered surfaces
- historical notes
- vague cleanup that is not tied to a spec item or explicit anti-regression need
