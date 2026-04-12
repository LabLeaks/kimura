# Docs Audit - 2026-04-13

This note audits the current documentation set against:
- the legacy narrative spec in [`_project/SPEC.md`](../SPEC.md)
- the obsolete extracted live spec in [`_project/ACTIVE_SPEC.md`](../ACTIVE_SPEC.md)
- the canonical `special` tree under [`../specs/`](../../specs/)
- the current CLI/tests under [`../../src/cli/`](../../src/cli/)
- the current underspecified queue in [`../BACKLOG.md`](../BACKLOG.md)

## Status

Addressed in the same cleanup pass:
- `_project/ACTIVE_SPEC.md` was reduced to a pointer-only compatibility stub
- `_project/SPEC.md` was reduced to migration notes instead of continuing as a second normative contract
- the template command surface now has canonical live claims in `specs/template.rs`
- several groomed backlog items were promoted into `@planned` claims under `specs/`
- README and product docs no longer describe the rename as generally unresolved

Still open after this pass:
- the newly added planned claims still need implementation and proof over time
- `template list` still has no direct product claim or proof
- any future legacy-spec commitments that still matter must be mined into `specs/` deliberately

## Findings

### 1. `_project/ACTIVE_SPEC.md` is obsolete in name only and still behaves like a second contract

Although [`_project/ACTIVE_SPEC.md:3`](../ACTIVE_SPEC.md:3) says the file is obsolete, it still
contains a full clause inventory beginning at [`_project/ACTIVE_SPEC.md:11`](../ACTIVE_SPEC.md:11).
That creates a split-brain contract surface next to `specs/`.

Concrete drift inside the file:
- it still presents extracted clause summaries as if they were active truth
- it lists template tests as meaningful contract material under
  [`_project/ACTIVE_SPEC.md:291`](../ACTIVE_SPEC.md:291) even though template behavior has no
  declared `special` claims
- it claims `PLANNED.TASK_COPY_LINEAGE` has source `src/cli/tests/rollup.rs` at
  [`_project/ACTIVE_SPEC.md:283`](../ACTIVE_SPEC.md:283), which is migration residue and not a real
  `special` proof path

Impact:
- readers can still treat this file as a canonical live contract even though the canonical live
  contract is now `mise exec -- special spec`
- it preserves stale traceability language from the old extracted-spec workflow

Recommended cleanup:
- reduce `_project/ACTIVE_SPEC.md` to a short tombstone that only points to `special spec`
- remove the embedded clause inventory entirely once no tooling references remain

### 2. `_project/SPEC.md` says it is legacy, but it still contains normative target-state product commitments that are not represented in `specs/`

The file explicitly demotes itself at [`_project/SPEC.md:3`](../SPEC.md:3), but it immediately
switches back into normative language with many `must` statements.

Examples of concrete commitments that are not represented as live or planned `special` claims:
- task start must emit a mandatory full execution brief including description, planned work,
  context pack, acceptance contract, and current `jj` binding:
  [`_project/SPEC.md:192`](../SPEC.md:192)
- task accept should render or point to the canonical review packet when a required review is
  missing: [`_project/SPEC.md:274`](../SPEC.md:274)
- retrieval input model is described far beyond the currently declared retrieval claim:
  [`_project/SPEC.md:386`](../SPEC.md:386)
- watcher/session/lease pause-resume and unreadable-unwritable friction are described in detail:
  [`_project/SPEC.md:402`](../SPEC.md:402)

Impact:
- the repo currently has three semantic layers:
  - old target-state prose in `_project/SPEC.md`
  - live/planned `special` claims in `specs/`
  - implementation/backlog notes in `_project/BACKLOG.md`
- readers cannot reliably tell which obligations are real current product claims versus aspirational
  design direction

Recommended cleanup:
- rewrite `_project/SPEC.md` into supporting narrative architecture/why material, or
- mine any still-intended commitments into `specs/` as live or `@planned` claims, then strip the
  normative language from this file

Concrete examples of that overreach:
- legacy `task start` promises a mandatory execution brief, explicit workspace path surfacing, and
  session-credential/lease-holder behavior in [`_project/SPEC.md:192`](../SPEC.md:192), while the
  live `special` claims only cover home creation/reuse and credential gating in
  [`../../specs/bootstrap_and_tasks.rs:39`](../../specs/bootstrap_and_tasks.rs:39) and
  [`../../specs/local_workflow.rs:8`](../../specs/local_workflow.rs:8)
- legacy retrieval describes nearby defs/tests/diffs/docs/patterns as retrieval inputs at
  [`_project/SPEC.md:386`](../SPEC.md:386), but the live claim only covers task context plus local
  intent in [`../../specs/local_workflow.rs:37`](../../specs/local_workflow.rs:37)
- legacy task status/show prose promises current `jj` binding and archived-try visibility at
  [`_project/SPEC.md:211`](../SPEC.md:211), but the live `special` claims only cover no-active
  messaging, acceptance summary, live subtasks, and rolled-up descendants in
  [`../../specs/bootstrap_and_tasks.rs:50`](../../specs/bootstrap_and_tasks.rs:50)
- legacy review prose specifies richer packet content and privileged-path framing than the narrower
  current `special` review claims in [`../../specs/acceptance_and_review.rs:45`](../../specs/acceptance_and_review.rs:45)

### 3. `_project/BACKLOG.md` still carries work that should already be in `@planned`

The backlog states the right rule at [`_project/BACKLOG.md:24`](../BACKLOG.md:24), but several items
violate it.

Concrete cases:
- `PLANNED.TASK_COPY_LINEAGE` is already a real planned claim in
  [`specs/roadmap.rs:2`](../../specs/roadmap.rs:2) while still duplicated in backlog at
  [`_project/BACKLOG.md:45`](../BACKLOG.md:45)
- `PLANNED_CANDIDATES.LIFECYCLE.TASK_START` is already specific enough to split into planned claims:
  [`_project/BACKLOG.md:38`](../BACKLOG.md:38)
- `PLANNED_CANDIDATES.WATCH` is already specific enough to split into planned claims:
  [`_project/BACKLOG.md:58`](../BACKLOG.md:58)
- `PLANNED_CANDIDATES.REVIEW` is already specific enough to split into planned claims:
  [`_project/BACKLOG.md:65`](../BACKLOG.md:65)

Impact:
- backlog is still carrying groomed product behavior instead of only underspecified gaps
- the repo is not yet following its own `@planned` rule consistently

Recommended cleanup:
- promote the concrete `TASK_START`, `WATCH`, and `REVIEW` future behavior into `specs/` as
  narrower `@planned` claims
- remove duplicate `PLANNED.TASK_COPY_LINEAGE` backlog ownership once backlog tracks only missing
  implementation/proof work around that planned claim

### 4. The template surface is real in code/tests but still absent from the canonical spec tree

The implementation and tests already expose a non-trivial template surface:
- template create/show stdout-vs-stderr contract:
  [`src/cli/tests/template.rs:8`](../../src/cli/tests/template.rs:8)
- template open prefers `VISUAL` over `EDITOR`:
  [`src/cli/tests/template.rs:35`](../../src/cli/tests/template.rs:35)

But the canonical `special` tree has no template claims. The only template-related live claim is the
task-create overlay behavior in [`specs/bootstrap_and_tasks.rs:31`](../../specs/bootstrap_and_tasks.rs:31),
which is a task-creation claim, not a template-command claim.

This gap is already visible in the docs:
- backlog admits the missing claims at [`_project/BACKLOG.md:76`](../BACKLOG.md:76)
- obsolete active spec still lists the template tests as unscoped residue at
  [`_project/ACTIVE_SPEC.md:291`](../ACTIVE_SPEC.md:291)

Impact:
- there is shipped CLI behavior with tests but no canonical product claim
- readers can mistake the old active-spec residue for legitimate coverage of a surface that is not
  actually in the contract

Recommended cleanup:
- either add explicit template claims under `specs/`
- or mark the template commands as intentionally out-of-contract until the surface is modeled

### 5. Top-level docs still describe the rename as partial even though the code/test surface is already `kimura`

The repo README still says the implementation is “mid-rename” and that lingering surfaces may still
say `tjj`: [`README.md:5`](../../README.md:5)

`_project/PRODUCT.md` has the same issue, and the wording is internally broken:
- it says the implementation is mid-rename at [`_project/PRODUCT.md:5`](../PRODUCT.md:5)
- it then says many surfaces still say `kimura` and that `kimura` is migration residue at
  [`_project/PRODUCT.md:6`](../PRODUCT.md:6)

That no longer matches the code/test surface, which is already `kimura`-named:
- CLI identity: [`src/cli/src/cli.rs:11`](../../src/cli/src/cli.rs:11)
- repo-local storage roots: [`src/cli/src/init.rs:124`](../../src/cli/src/init.rs:124)
- user-local state root: [`src/cli/src/state.rs:7`](../../src/cli/src/state.rs:7)
- test harness binary lookup: [`src/cli/tests/common/exec.rs:13`](../../src/cli/tests/common/exec.rs:13)

Impact:
- docs overstate rename uncertainty
- readers are told to distrust naming that is already settled across the actual implementation

Recommended cleanup:
- change these docs to describe `kimura` as the settled product identity
- if any compatibility/migration residue remains, describe it narrowly as legacy doc or adopter
  compatibility cleanup rather than a general mid-rename state

### 6. `SPECIAL_MIGRATION.PROOF_AUDIT` is stale after the first claim-level audit pass

Backlog still says a large number of verifies need claim-by-claim honesty review:
[`_project/BACKLOG.md:32`](../BACKLOG.md:32)

That was true at migration start, but the first pass has already audited the currently declared live
claims and tightened the weak proofs in the test suite.

Impact:
- backlog no longer reflects the current audit stage
- it makes proof quality look less advanced than it is

Recommended cleanup:
- rewrite this item to track only remaining unaudited or undeclared surfaces, such as template
  commands and any new claims added after the first audit pass

## Suggested Next Moves

1. Tombstone `_project/ACTIVE_SPEC.md` down to a pointer-only file.
2. Convert the still-intended target-state commitments in `_project/SPEC.md` into:
   - `@planned` claims where behavior is already specific
   - supporting architecture prose everywhere else
3. Add or explicitly defer the template command surface in `specs/`.
4. Narrow README and `_project/PRODUCT.md` so they stop describing the rename as unresolved.
5. Rewrite backlog to honor its own rule: underspecified gaps only, with groomed future behavior
   moved into `@planned`.
