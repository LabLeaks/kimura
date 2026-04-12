# Historical Note: `kimura` Surface vs Native `jj`

This document is retained only as historical implementation context.

Do not treat it as current product truth.
Canonical living truth now lives in:
- [`../_project/PRODUCT.md`](../_project/PRODUCT.md)
- [`../specs/`](../specs/)
- [`../_project/BACKLOG.md`](../_project/BACKLOG.md)

Current high-level conclusion:
- `jj` owns VCS substrate such as changes, workspaces, bookmarks/remotes, and recovery primitives
- `kimura` owns tasks, immutable task contracts, checks/reviews/signoff, watcher policy, task-workspace capability authorization, retrieval packets, and rollup provenance
- `task accept` replaced the old `task close` framing
- bookmark/publication workflows are out of `kimura` scope
- explicit task-workspace paths plus capability enforcement replaced concealed-path task-workspace ideas as the mainline model

For the current detailed boundary, use:
- [`jj-kimura-mapping.md`](./jj-kimura-mapping.md)
- [`../_project/research/task-rollup-substrate-audit.md`](../_project/research/task-rollup-substrate-audit.md)
- [`jj-do-try-audit.md`](./jj-do-try-audit.md)
