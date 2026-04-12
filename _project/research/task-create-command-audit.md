# Task Create Command Audit

This audit reviews `kimura task create` against the current spec contract:
- task creation writes the immutable task contract
- active-task parent inference is task-first default behavior
- `--parent` overrides the inferred parent
- `--no-parent` forces a root task
- child tasks inherit parent context recursively by default
- the default template applies first
- an explicit template overlays on top of the default template

## Current Surface

Current command shape:
- `kimura task create [--parent <task-id> | --no-parent] [--template <ref>] <title...>`

Current implementation does:
- parse typed create args through `clap`
- infer the active task as parent when neither `--parent` nor `--no-parent` is set
- create the task envelope with repo-default canonical refs
- apply the default template when present
- apply an explicit template second, skipping duplicate application when it resolves to the default template path
- inherit parent context after template application
- persist the task through the normal task-file DTO/domain boundary
- render a small typed result at the command edge

## Current Assessment

Spec adherence is now directly covered:
- parent inference is covered
- `--no-parent` root behavior is covered
- explicit parent override is covered
- recursive context inheritance is covered through persisted parent context
- default-template plus explicit-template overlay order is covered

Stringiness is low here:
- title and template refs are legitimate user/config strings
- parent selection is typed CLI state, not ad hoc parsing
- result rendering is centralized instead of inline message assembly
- no legacy stringly workflow-state branching remains in this command path

## Direct Rust Coverage

The split integration suite now covers:
- `task_create_infers_active_parent_and_inherits_parent_context`
- `task_create_no_parent_forces_root_even_with_active_task`
- `task_create_explicit_parent_overrides_active_task_and_inherits_recursively`
- `task_create_applies_default_template_then_explicit_template_overlay`

## Remaining Gaps

- no extra graph validation exists beyond persisting `parent_task`
- that is acceptable for now because the product contract does not currently require stronger structural validation at creation time

## Bottom Line

`task create` is now in good shape:
- the spec contract is explicit
- the implementation matches it
- the command surface is directly covered in the Rust harness
- remaining work on task-graph behavior belongs in downstream lifecycle commands, not here
