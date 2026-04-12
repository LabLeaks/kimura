# Historical Note: `jj`-Native First

This note is retained as historical rationale for the `jj`-native cleanup direction.

Do not treat it as the canonical implementation plan.
Current living truth now lives in:
- [`../_project/PRODUCT.md`](../_project/PRODUCT.md)
- [`../specs/`](../specs/)
- [`../_project/BACKLOG.md`](../_project/BACKLOG.md)

Still-correct takeaway:
- when `jj` already has the substrate primitive, `kimura` should wrap, constrain, and explain it instead of inventing a parallel VCS layer

What changed since the original note:
- `task accept` replaced the old `task close` language
- bookmark/publication ownership was removed from `kimura`
- rollup became the local task-integration primitive
- explicit task-workspace paths plus capability-based watcher enforcement became the task-workspace direction

Use current docs for the active plan, not this note.
