# Init Command Audit

## Purpose

This audit reviews `tjj init` against the current bootstrap contract:
- reuse an existing `jj` repo when present
- adopt an existing Git repo into colocated `jj`
- create a new repo only when `--vcs` is explicit
- fail clearly in an empty directory when no substrate can be detected

## Current State

### Empty directory without `--vcs`

Current behavior:
- `tjj init` fails
- the error points the user at `tjj init --vcs=jj`

Assessment:
- aligned with the current product contract
- avoids silently creating substrate the user did not ask for

### Existing `jj` repo

Current behavior:
- `tjj init` reuses the existing `jj` repo
- it bootstraps `tjj` files on top

Assessment:
- aligned with the task-first wrapper model
- `tjj` is not trying to redefine the underlying VCS substrate

### Existing Git repo

Current behavior:
- `tjj init` adopts the existing Git repo into colocated `jj`
- then bootstraps `tjj`

Assessment:
- aligned with the current spec
- keeps Git compatibility without making Git the primary workflow model

### Empty directory with `--vcs jj`

Current behavior:
- `tjj init --vcs jj` creates a new colocated `jj` repo
- then bootstraps `tjj`

Assessment:
- aligned with the current product contract

## Bottom Line

`tjj init` is now in reasonable shape on both behavior and output.

What is covered explicitly:
- empty-dir failure without explicit `--vcs`
- new `jj` repo bootstrap
- existing `jj` reuse
- existing Git adoption

## Recommended Next Work

1. Keep these bootstrap cases in Rust integration tests, not only smoke.
2. Only add more `init` complexity if the product contract changes; the current surface is intentionally small.
