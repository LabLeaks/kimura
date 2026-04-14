# kimura Hooks

This folder is for plugin hook configuration and hook helpers.

Current first hook model:
- plugin-driven Codex hooks declared via `./hooks.json`
- repo-local example hook config still exists as a reference bootstrap artifact
- current live enforcement uses `Stop`
- `Stop` is the current primary enforcement point
- the repo-local stop guard reverts tracked repo edits with `jj restore` when they occur outside an active `kimura` task or explicit bypass
- the plugin hook config lives at `/hooks.json`
- the repo-local example hook config lives at `/.codex/hooks.kimura.example.json`

Current blocker:
- in live rehearsal, `codex exec` still did not execute the plugin Stop hook even after:
  - plugin manifest hook wiring
  - local marketplace wiring
  - `codex_hooks` feature enablement
- but `codex exec` is not the authoritative oracle for turn-bound `Stop` behavior
- the next real check should use the remote-harness approach described in `../_project/PRODUCT.md` rollout guidance and the hook/watch architecture direction in `../_project/adrs/0002-runtime-state-machine-hybrid.md`

Design reference:
- `../specs/watch.rs`
- `../_project/adrs/0002-runtime-state-machine-hybrid.md`
