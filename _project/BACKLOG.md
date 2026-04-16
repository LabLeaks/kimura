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

1. Human-led collaboration default flow
   - idea:
     - make the normal `kimura` story explicitly human-led:
       - shape task
       - enter or resume task workspace
       - collaborate with the agent in place
       - review, redirect, or accept with clear operator control
     - tighten the ergonomics and operator visibility for that path before investing in deeper autonomous orchestration
   - why it stays here:
     - recent dogfood exposed that the product works better as a human-plus-agent collaboration tool than as a pure agent handoff substrate
     - the exact default command and UX story still needs shaping across in-session tool use, work launch, task summaries, review handoff, and recovery surfaces
     - this is product direction with architecture consequences, but not yet a single precise `specs/` slice

2. Bounded delegation workflow
   - idea:
     - define a first-class path for handing off simpler, well-scoped, high-confidence subtasks to an agent while keeping the human as the active control loop
     - make that path package context and acceptance clearly, then make recovery and closeout boring
   - why it stays here:
     - the product lesson is not "no handoff"; it is "bounded handoff only"
     - the exact line between ordinary collaboration and delegated work still needs shaping
     - this likely spans task creation, task graph design, review signaling, and task summaries rather than one isolated contract claim

3. Launch/runtime simplification around the new default flows
   - idea:
     - reduce the number of primary launch/runtime paths so the product has one obvious collaborative path and one obvious bounded-delegation path
     - remove or demote legacy automation shapes that only exist to support deeper unattended orchestration
   - why it stays here:
     - recent failures were driven as much by launch/runtime complexity as by task-shaping problems
     - the product direction now favors simpler collaborative and delegated flows rather than deeper orchestration
     - the exact simplification plan still spans presets, session launch, review handoff, and recovery behavior

4. Default task visibility in the agent harness
   - idea:
     - surface task context by default inside a human-plus-agent terminal or IDE harness instead of expecting repeated explicit `task show`-style lookups
     - likely include:
       - task description and planned work
       - current status and parent/child context
       - acceptance contract and review state
       - active `do` / `try` state
       - current packet / revision / review packet pointers
       - obvious blocked-or-ready signals
   - why it stays here:
     - the product is increasingly a tool surface inside a human-plus-agent session, so hidden task state becomes a real usability failure
     - the exact default surface still needs shaping across launch output, summaries, and ongoing in-session refresh behavior
     - this is clearly important product work, but not yet one precise spec slice

5. Task/revision packet handoff
   - idea:
     - decide whether the now-explicit task execution packet should grow into a more structured machine-readable artifact or stay as a bounded text packet
   - why it stays here:
     - `task check` now materializes a revision packet for the next work attempt, `task work` carries it when present, and the session-backed review path refreshes that packet after one-shot review
     - the remaining gap is the long-term packet shape and how broadly the handoff should be surfaced outside the current CLI/session path
     - it is not yet decided which parts belong on `task check`, `task status`, or future TUI surfaces

6. Worker-triggered reviewer handoff
   - idea:
     - let a completed worker session trigger its own privileged reviewer handoff instead of depending on a human to notice completion and run `task review`
     - keep the reviewer authority boundary intact while making the ordinary `task work` -> `task review` transition feel like one coherent workflow
   - why it stays here:
     - the current `commercebox` ceiling run exposed this as a real expectation gap in `kimura`
     - the worker can finish its bounded work turn cleanly today, but review still depends on an external manual trigger
     - the right shape is not decided yet: explicit enqueue, automatic follow-on launch, or a lighter review-needed state surfaced in the control plane

7. Rollup provenance/readiness UX
   - idea:
     - surface clearer operator-facing readiness and provenance context around rollup selection and outcomes
   - why it stays here:
     - core rollup behavior is already live in `specs/`
     - the remaining UX surface is still too vague to state as exact product claims

8. Task execution history tree and selection UX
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

9. `kimura` x `special` task/spec linkage
   - idea:
     - optionally require certain task classes, especially code-touching work, to reference one or more valid `special` spec ids
   - why it stays here:
     - initial planned claims should live in `specs/`, but the exact enforcement surface is still unclear
     - it is not decided whether validation belongs at task create, task start, task accept, or by task type/profile
     - the UX for soft association versus required association is still underdefined

10. Git repo adoption with local `jj` layering
   - idea:
     - make `kimura` usable in an ordinary Git repo while `jj` remains a local augmentation layer and teammates can keep using normal Git branches, PRs, and review flows
   - why it stays here:
     - the exact interop guarantees are still unclear
     - it is not decided which parts should become product contract versus operator guidance
     - the relationship between rollup targets, local bookmarks, and shared Git workflows is still underdefined

11. Test harness policy duplication
   - idea:
     - strip product-policy logic out of `src/cli/tests/common/*` so the harness stops reimplementing task/workspace rules
   - why it stays here:
     - the current helpers still recompute contract digests, rewrite task files, derive JJ state, and bind workspaces
     - this is architecture debt and quality risk, not a new product surface
     - the cleanup needs a deliberate migration toward more setup through production paths

12. Unified write-policy seam
   - idea:
     - collapse the `writes only during active do/try` contract into one clearly owned runtime path instead of splitting it across local execution, execution authorization, and watcher reconciliation
   - why it stays here:
     - the product rule is already clear, but the implementation ownership is still fragmented
     - this is primarily architecture and maintainability work, not a missing product contract

13. Shared model and read-model coupling reduction
   - idea:
     - keep shrinking `model.rs` and narrow renderer inputs toward owned read models instead of storage-shaped bags
   - why it stays here:
     - recent work improved task-view rendering, but `model.rs` is still a hotspot and some shared shape coupling remains
     - this is ongoing architecture quality work rather than a single new spec slice

14. `kimura` code-quality review automation adapted from `special`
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

15. Managed `tmux` launch preset
   - idea:
     - offer a nicer managed `tmux`-based work or review preset instead of only spawning fresh shells or editors
   - why it stays here:
     - the high-level product direction is clear, but the pane/session lifecycle, naming, attach behavior, and cleanup rules are still underdefined
     - it should not distort the simpler preset-or-command launch substrate before that substrate is settled

16. Codex app-server one-shot preset cutover
   - idea:
     - keep the Codex app-server path strictly one-shot and fire-and-forget rather than drifting into a multi-turn orchestration surface
     - decide what app-server output should be surfaced during one-shot task work and review beyond plain agent-message deltas
     - tighten the bounded work/review execution packet shape carried into the supervised turn
   - why it stays here:
     - the high-level product direction is clear in `_project/PRODUCT.md` and the live `specs/task_launch.rs` claims
     - the default session path is now live, but the exact one-shot output surface is still underdefined
     - the remaining work is a mix of adapter architecture and product-shaping

17. Fusebox-style hybrid local-isolation model
   - idea:
     - explore a stronger future local-isolation story where tasks run inside containers or similarly fabricated environments while still being able to reach back out to the host for selected native tooling
     - use a Fusebox-style execution bridge so isolated tasks can invoke approved host toolchain surfaces without collapsing back into full same-machine ambient authority
     - evaluate whether that hybrid model could eventually support a stricter local-isolation mode than the current task-environment opening model
   - why it stays here:
     - this is explicitly future-facing architecture research, not part of the current launch path
     - the value depends on later evidence that same-machine task environments are insufficient for some threat or workflow boundary
     - the execution bridge, trust boundary, and host-tool mediation model are still too underdefined to present as planned product contract

18. First-class `kimura skills install`
   - idea:
     - add a supported installer command for the repo workflow skills so adopter repos do not need hand-copied or hand-linked `kimura` skill directories
     - make the installed result self-contained under the adopter repo instead of symlinking back into the `kimura` source tree
   - why it stays here:
     - the benchmark setup in `commercebox` exposed this as a real product gap
     - `special` already has a supported skill installer, but `kimura` does not
     - the workflow is usable with manual copied skills for now, so this is important follow-on product work rather than a blocker to the current run

## Not The Backlog

These do not belong here:
- broad research themes with no likely follow-on action
- already implemented and honestly covered surfaces
- historical notes with no current decision value
- vague cleanup with no plausible owner or next shaping step
