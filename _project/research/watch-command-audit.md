# Watch Command Audit

## Purpose

This audit reviews the `watch` command family against the current product contract:
- watcher enforcement must fail closed
- protected-path policy is repo-defined
- session additions/ignores are allowed overlays
- command output should stay renderer-driven at the edge instead of ad hoc command-layer strings

## Commands Reviewed

- `watch start`
- `watch add`
- `watch remove`
- `watch list`
- `watch status`
- `watch stop`

## Current State

### `watch start`

Current behavior:
- starts the watcher with configured/default poll interval
- accepts session-scoped additions and ignores
- prints a structured start result plus current status

Assessment:
- aligned with the current contract
- command output is now renderer-driven

### `watch add` / `watch remove` / `watch list`

Current behavior:
- mutate or show protected watch scopes
- now render through explicit watch-scope render helpers

Assessment:
- aligned with the current contract
- output shape is now intentional instead of command-local string assembly

Coverage:
- explicit CLI output contract is now covered in Rust integration tests

### `watch status`

Current behavior:
- reports running state, files, lease status, authorization, and last restore state
- exits nonzero when the watcher is not running

Assessment:
- aligned with the operational contract
- renderer-driven output is already in place

### `watch stop`

Current behavior:
- requests watcher stop and prints status
- exits nonzero if nothing was stopped

Assessment:
- acceptable for now
- the behavior is explicit and visible

## Bottom Line

The watch command family is now in reasonable shape on both behavioral and output-structure grounds.

What is already good enough:
- fail-closed enforcement behavior
- session overlay handling
- renderer-driven start/add/remove/list/status/stop output

What still may warrant follow-on work:
- richer operator guidance for common stopped/not-running states
- deciding whether any watch subcommands should surface more direct remediation hints

## Recommended Next Work

1. Keep watcher behavioral invariants covered in the Rust harness.
2. Keep the scope-output contract covered in the Rust harness.
3. Only add more watch output structure if it improves operator actionability rather than just increasing verbosity.
