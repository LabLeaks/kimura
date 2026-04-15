# Handoff

## Current State

- Architecture overlay is code-colocated and clean:
  - `special lint` passes
  - `special modules` materializes the module tree from source-local tags
- Latest architecture checkpoint:
  - `2dbba687` `checkpoint: tighten architecture boundaries and module intent`
- Current working copy after that checkpoint:
  - `7a5705ec` `wip: continue architecture and quality work`

## Latest Completed Slice

- made fork workspace seeding policy explicit in `src/cli/src/task_lifecycle.rs`
- replaced hidden copy policy in `src/cli/src/workspace.rs` with neutral `sync_directory_contents(...)`
- made `src/cli/src/task_history.rs` consume runtime-supplied JJ snapshots instead of querying live JJ state itself
- narrowed `src/cli/src/render/task_view.rs` to owned read models from `src/cli/src/task_view.rs`
- tightened several module descriptions so the architecture overlay matches code reality more closely

## Verified

- `mise exec -- special lint`
- `special modules KIMURA.RUNTIME.LOCAL_EXECUTION --verbose`
- `MISE_CACHE_DIR=/tmp/kimura-mise-cache mise exec rust@stable -- cargo check`
- `MISE_CACHE_DIR=/tmp/kimura-mise-cache mise exec rust@stable -- cargo test --test local_workflow --test task_fork --test accept_view --test init_create`

## Important Context

- The user wants an architecture audit discipline similar to the earlier spec audit:
  - module and area definitions must stay clear, tight, rich, and synced with reality
- All subagents should be closed when their scoped work is complete unless the user explicitly says the task is long-running and multi-step.
- The user was specifically exploring code-quality automation based on `special`'s Codex/Spark review flow.

## Key Open Items

1. Remove product-policy duplication from `src/cli/tests/common/*`.
2. Unify the write-policy seam across local execution, execution authorization, and watcher reconciliation.
3. Keep shrinking shared-shape coupling, especially `model.rs`.
4. Design a `kimura` local-only implementation-quality review flow modeled on `special`:
   - diff-scoped by default
   - fast/default/smart model selection
   - syntax-aware snippet extraction
   - chunked warn-only structured output
   - explicitly not a spec or architecture review

## `special` Review Audit Takeaway

- `special`'s release review is a local-only implementation-quality tool, not CI automation and not part of release publication.
- Two noteworthy follow-ups from that audit:
  - its test-file suppression in diff-only fallback is too broad
  - its dry-run preview payload has a validator that is defined but not actually wired into the script
