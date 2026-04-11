# Task Subtree And Rollup Audit

This audit reviews the combined parent/subtask and rollup contract across the command surface:
- child tasks inherit parent context at creation time
- parents cannot accept while live descendants remain
- descendants must accept and then roll up before the parent can accept
- cancel cascades through descendants with normal delete/archive behavior
- task views distinguish live subtasks from rolled-up descendants
- rollup remains thin over native `jj` graph operations

## Current State

The product model is now coherent across the landed commands:
- `task create` establishes the dependency edge and inherited context
- `task accept` blocks on live descendants
- `rollup` moves accepted descendant work upward and archives rolled-up tasks
- `task status` / `task show` surface the resulting subtree state explicitly
- `task cancel` cascades through the same subtree recursively

Direct coverage exists across those surfaces:
- child-context inheritance
- descendant-blocked acceptance
- recursive cancel behavior
- parent archival on descendant history
- rolled-up descendant visibility
- accepted-parent rejection when descendants are still unrolled
- sibling rollup into an open parent
- top-level rollup onto configured base

## Audit Finding: Ancestor/Descendant Selection Conflict Looks Unreachable

`rollup.rs` still contains an explicit `RollupSelectionAncestorConflict` branch for selecting an ancestor and descendant together.

Under the current lifecycle, that state appears unreachable:
- a parent cannot be accepted while a descendant is still live
- `rollup` only operates on accepted active tasks
- once a descendant rolls up, it is archived and no longer part of the active selectable task set

That means the current branch is probably one of:
- dead defensive code
- future-proofing for a lifecycle we do not currently support

Either way, it should not be treated as a current behavioral contract without a reachable scenario.

## Recommended Follow-On

1. Decide whether `RollupSelectionAncestorConflict` should remain as defensive code or be removed.
2. If it remains, document the intended future state where it could trigger.
3. Keep the current spec harness focused on reachable subtree/rollup invariants rather than synthetic unreachable states.
