# `do` / `try` / `done`: Spec vs Native `jj`

This is supporting substrate analysis, not canonical product truth.
Use [`../../specs/`](../../specs/) and [`../PRODUCT.md`](../PRODUCT.md) for the living contract.

This audit treats the `kimura` spec as fixed and current `jj` behavior as the substrate to compare
against.

The question is not:
- "Can `jj` do something vaguely similar?"

The question is:
- "Can we preserve the documented `kimura` contract with thinner wrappers on native `jj` primitives?"

## Spec Sources

Primary local spec sources:
- `specs/`
- `_project/PRODUCT.md`
- `_project/adrs/0002-runtime-state-machine-hybrid.md`

Current official `jj` references consulted:
- Working copy: <https://jj-vcs.github.io/jj/latest/working-copy/>
- Bookmarks: <https://jj-vcs.github.io/jj/latest/bookmarks/>
- CLI reference: <https://jj-vcs.github.io/jj/latest/cli-reference/>

Relevant current native commands:
- `jj new`
- `jj squash`
- `jj split`
- `jj undo`
- `jj op restore`
- `jj workspace add`

## Classification Legend

- `native jj`
  `jj` already has a matching first-class concept or operation.
- `thin wrapper`
  `jj` has the substrate, but `kimura` still needs workflow-specific policy, naming, or UX around it.
- `must remain kimura state`
  this is part of the `kimura` product contract and is not a native `jj` concept.

## Requirement Audit

### 1. `do` is the active linear local change boundary inside a task

Spec:
- `do` is the current intended local step inside a task
- only one active `do` exists at a time within a task/workspace

Classification:
- active linear change substrate: `native jj`
- task-scoped interpretation and one-active-`do` rule: `must remain kimura state`

Why:
- `jj` already has an active working-copy change
- `jj` does not know what a `kimura` task is, nor that a particular working-copy change is the active
  "do" for that task

Implication:
- do not build a parallel VCS representation of the active change
- do keep task/mode policy in `kimura`

### 2. `kimura do "description"` starts a fresh active linear `do` from the current live task state

Spec:
- declare intended local change
- build and emit local retrieval packet
- open active linear change scope

Classification:
- fresh editable change: `native jj`
- local intent description and retrieval packet: `must remain kimura state`
- command UX and policy: `thin wrapper`

Why:
- `jj new` is the natural substrate for "start a fresh local lane"
- retrieval/context injection is a `kimura` product behavior, not a VCS primitive

Implication:
- the current `do` flow should likely wrap `jj new` or current-working-copy semantics
- retrieval output should stay in `kimura`

### 3. `try` is an optional speculative branch set from one shared local origin

Spec:
- the first `try` records a shared try origin
- later tries in the same set reset to that same origin
- experimentation stays separate from the active linear path

Classification:
- speculative alternate changes: `native jj`
- shared-origin try-set policy: `thin wrapper`
- explicit "try set" as a product object: `must remain kimura state`

Why:
- `jj` can represent alternate changes and parallel lines of work
- but "these speculative alternatives belong to one try set with one immutable origin" is a
  `kimura` rule, not a native `jj` concept

Implication:
- native `jj` changes can likely replace patch artifacts
- but the try-set grouping and origin contract probably still need small `kimura` metadata

### 4. Archived tries are stored speculative diffs tied to the task

Spec:
- archived tries remain inspectable
- archived tries may be promotable later
- archived-try identity is task-scoped integer ids
- canonical reference is `<task_id>:<try_id>`

Classification:
- inspectable historical alternate change: `native jj`
- task-scoped archived try identity and catalog: `must remain kimura state`
- promotion UX by try id: `thin wrapper`

Why:
- `jj` history can hold speculative alternatives
- but `jj` does not provide:
  - task-scoped try ids
  - a task-local archived-try catalog
  - canonical references like `1:2`

This is the key non-obvious constraint.

Implication:
- native `jj` changes can likely be the archived payload
- patch files should be treated as scaffolding
- but a small `kimura` index from `<task_id>:<try_id>` to native `jj` change ids likely remains necessary

### 5. `kimura try "description"` starts or continues a try set from the current live task state

Spec:
- first try records shared origin and opens speculative branch
- later try archives current speculative branch, resets to origin, opens new speculative branch

Classification:
- opening speculative branches: `native jj`
- resetting to a defined origin and parking the previous branch in a task-local archive:
  `thin wrapper`

Why:
- `jj new`, `jj split`, and related history-editing primitives can express alternate changes
- but the exact try-set progression is product policy

Implication:
- this is the highest-overlap area and the best first candidate for simplification
- but the archived-try contract means we cannot just say "a try is whatever commit happens to exist"

### 6. `kimura do --try <id>` promotes a stored try into the active linear path

Spec:
- take the selected try diff up to its current point
- materialize it as the active `do`
- keep `done` as the only close verb
- after promotion, the agent may continue editing

Classification:
- moving change content between revisions: `native jj`
- selecting archived try by task-local id and preserving active-`do` semantics: `thin wrapper`

Why:
- `jj squash` is the strongest native candidate for promotion-style change movement
- but "promote archived try `1:2`" depends on the `kimura` archived-try catalog

Implication:
- promotion should become native `jj` change movement, not patch replay
- but product-level try identity still has to remain

### 7. `done` closes the active `do` and records its resulting checkpoint/state

Spec:
- `done` closes the active `do`
- does not accept the task
- is the only command that closes an active `do`

Classification:
- VCS mutation may be optional or minimal: `thin wrapper`
- closing the `do` mode and enforcing that `done` is the only close verb: `must remain kimura state`

Why:
- `jj` does not have a native concept named "done" tied to task policy
- the actual underlying VCS effect may be as small as "nothing beyond current change state" or
  "open a fresh empty working-copy change"

Implication:
- `done` likely remains a real `kimura` command
- but it should operate over native `jj` change state, not custom patch/archive machinery

### 8. Archived tries are not guaranteed to reapply cleanly against later task state

Spec:
- system should not pretend replay is guaranteed

Classification:
- divergence/conflict reality: `native jj`
- user-facing promise about non-guaranteed promotion/replay: `must remain kimura state`

Why:
- this is a product contract about honesty of behavior, not a VCS primitive

Implication:
- if promotion uses native `jj` change movement instead of patch replay, the same honesty rule still applies

### 9. Every JJ-visible workspace edit should be attributable to an active `do` or active try

Spec:
- watcher/lease enforcement is task-scoped and mode-aware

Classification:
- JJ-visible restoration substrate: `thin wrapper`
- policy that ties edits to active task/`do`/try state: `must remain kimura state`

Why:
- `jj restore` gives the restoration primitive
- but the authorization model is `kimura` workflow policy

Implication:
- watcher logic stays a `kimura` concern even if local change representation becomes more `jj`-native

## Bottom Line

### What can probably collapse into native `jj`

- patch archival as the payload for archived tries
- custom replay via `git apply`
- some of the current local-change switching mechanics

### What probably remains as thin wrappers

- creating/promoting speculative alternatives
- binding task-local try ids to native `jj` changes
- enforcing shared-origin try-set semantics

### What must remain `kimura` product state

- task identity and task acceptance
- active task binding
- try-set membership/origin semantics
- archived try catalog and task-scoped try ids
- watcher authorization rules
- retrieval packet generation

## Corrected Design Direction

The right target is probably not:
- "remove all custom try state"

The right target is more likely:
- use native `jj` changes as the archived try payload
- keep a small `kimura` metadata layer that maps `<task_id>:<try_id>` to native `jj` change ids and
  preserves try-set/origin semantics

That preserves the spec while deleting the most VCS-like custom scaffolding.

## Recommended Next Step

Prototype one narrowed redesign:

## 2026-04-14 Implementation Audit Update

The current codebase is using JJ reasonably well for graph and workspace mechanics, but there are
still a few important substrate-boundary issues:

### Good current JJ leverage

- repo bootstrap/adoption lives on native JJ/Git commands in [src/cli/src/vcs.rs](/Users/gk/work/lableaks/projects/kimura/src/cli/src/vcs.rs)
- JJ workspace/root queries now also live behind [src/cli/src/vcs.rs](/Users/gk/work/lableaks/projects/kimura/src/cli/src/vcs.rs) instead of being split through `workspace.rs`
- task workspaces use native `jj workspace add` / `jj workspace forget`
- rollup uses native JJ graph edits:
  - `jj new`
  - `jj duplicate`
  - `jj edit`
  - `jj squash`
- try promotion/restore uses native JJ change duplication and restore rather than patch replay
- the first active `do` now projects its intent into the current JJ change description instead of keeping that title only in local runtime metadata

### Important current gaps

- `jj duplicate` handling is brittle.
  - [src/cli/src/vcs.rs](/Users/gk/work/lableaks/projects/kimura/src/cli/src/vcs.rs) parses human command output from `jj duplicate`
  - that should move to a more stable substrate mechanism if JJ exposes one
- live task binding still mirrors JJ state fairly aggressively.
  - [src/cli/src/workspace_lifecycle.rs](/Users/gk/work/lableaks/projects/kimura/src/cli/src/workspace_lifecycle.rs)
  - [src/cli/src/task_history.rs](/Users/gk/work/lableaks/projects/kimura/src/cli/src/task_history.rs)
  - this is better than before, but we should keep checking whether each mirrored JJ field is truly needed as product state

### Homegrown state that is still justified

- task identity and task graph
- acceptance/check/approval state
- archived try ids and task-local try topology
- watcher authorization policy
- recovery authority and artifacts

These are not JJ concepts and should remain `kimura` state even after a deeper substrate pass.

### Recommended next substrate pass

1. Reduce mirrored live JJ state where it is only acting as cached substrate detail rather than
   durable product state.
2. Replace brittle command-output parsing with more stable JJ-facing primitives wherever possible.
3. Keep checking that task-local topology metadata is only preserving product meaning, not duplicating
   native JJ history bookkeeping without a user-facing reason.

1. represent archived tries by native `jj` change ids instead of `.patch` files
2. keep task-scoped try ids in `kimura` metadata
3. model promotion as native `jj` change movement
4. verify the result against the requirements above before deleting the old path
