# Session Handoff 2026-04-10

This file is temporary session context only.

Canonical living project truth belongs in:
- [`../_project/PRODUCT.md`](../_project/PRODUCT.md)
- [`../_project/SPEC.md`](../_project/SPEC.md)
- [`../_project/BACKLOG.md`](../_project/BACKLOG.md)

## Current Repo State

Recent implementation slices have landed around:
- task-first `jj` workspace-home handling
- managed task-home local execution now resolves the correct underlying `jj` workspace
- durable archived tries backed by native `jj` changes
- first-slice `tjj rollup` with repo-local provenance records
- immutable task contracts
- `task check` / `task review` / `task signoff` / `task accept` split
- review-signoff verification bound to current task state
- watcher fail-closed behavior

Verification currently expected before accepting new slices:
- `mise exec rust@stable -- cargo check --manifest-path src/cli/Cargo.toml`
- `mise exec rust@stable -- cargo test --manifest-path src/cli/Cargo.toml`
- `./scripts/smoke_cli.sh`

## Temporary Reminder

If anything in this file starts to look like durable product or process truth, move it into `_project/` instead of extending this handoff note.
