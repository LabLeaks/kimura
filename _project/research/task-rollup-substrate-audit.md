# Task Rollup Substrate Audit

## Purpose

This audit checks the newly accepted `rollup` primitive against native `jj` capabilities.

The goal is not to ask whether `jj` can do something vaguely similar. The goal is to decide:
- what native `jj` graph operations should carry rollup
- what thin `kimura` coordination still has to exist
- what task-level provenance must remain durable `kimura` state

## Inputs

Canonical product docs:
- `_project/PRODUCT.md`
- `specs/`
- `_project/prds/task-rollup-workflow.md`

Current official `jj` references reviewed:
- Working copy: <https://docs.jj-vcs.dev/latest/working-copy/>
- CLI reference: <https://docs.jj-vcs.dev/latest/cli-reference/>

Current native `jj` command surface consulted:
- `jj new --help`
- `jj rebase --help`
- `jj squash --help`
- `jj split --help`
- `jj duplicate --help`
- `jj parallelize --help`
- `jj abandon --help`
- `jj workspace --help`

## Rollup Contract To Preserve

From the current spec and PRD:
- `rollup` is the local task-integration primitive
- only closed tasks are eligible
- rollup produces one clean local integrated line on a chosen base
- rolled-up tasks are archived, not deleted
- provenance for included tasks must be preserved
- rollup is distinct from publish
- rollup is distinct from raw branch-merge semantics
- subtask rollup is fractal: descendants roll up into parent before parent rolls up further

## Native `jj` Substrate

Native `jj` already provides the needed graph-editing building blocks:
- `jj new` for opening a fresh change on a chosen parent/base
- `jj rebase` for moving a revision or revision set onto a new base
- `jj squash` for folding one change into another
- `jj split` for cutting a change into smaller pieces when cleanup is needed
- `jj duplicate` for preserving a source revision while deriving a new integration line
- `jj parallelize` for restructuring sequential revisions into parallel siblings when necessary
- `jj abandon` for cleaning up temporary integration revisions if the workflow leaves behind extra scaffolding

Bottom line:
- native `jj` is sufficient substrate for local graph surgery
- `rollup` does not need a parallel patch/archive VCS inside `kimura`

## Classification

### Native `jj`

- graph-editing operations used to assemble a clean local line
- workspace-local change creation and rewriting
- revision movement and cleanup after integration

### Thin `kimura` wrapper

- selecting tasks rather than raw revisions
- mapping selected tasks to the corresponding live `jj` changes
- choosing the target base from task/repo workflow policy
- sequencing descendant-before-parent integration rules
- rendering a task-first result instead of a raw revision-only result

### Must remain durable `kimura` state

- which tasks were rolled up
- whether a task has already been rolled up into its parent or a higher-level unit
- archive semantics for source tasks
- provenance sufficient to answer “what tasks became this integrated line?”

## Main Design Pressure

The main risk is not lack of native graph power. The main risk is over-inventing product state where native `jj` history already captures enough.

So the default design rule should be:
- let native `jj` carry the integration graph
- add the smallest durable `kimura` metadata needed for task provenance and archive semantics

That argues against:
- patch-file-based rollup payloads
- parallel “integration objects” that duplicate the `jj` graph without adding task-level value
- task-merge bookkeeping that can be derived directly from durable task provenance records

## Likely Minimal `kimura` Additions

The product contract appears to require at least:
- task archive metadata indicating that a task was rolled up rather than canceled
- a provenance record connecting archived source tasks to the resulting integrated line

What is still intentionally unsettled:
- whether that provenance belongs directly on archived task records
- or in a small dedicated rollup record

The current evidence favors starting with the smallest thing that can work:
- archive source tasks
- record the resulting change id/base plus included task ids
- avoid introducing a larger integration object unless testing shows it is necessary

## Implications For Existing Commands

Rollup changes the surrounding task command audit:
- `task accept` must enforce descendant acceptance and descendant rollup before a parent is eligible for higher-level rollup
- `task show` and `task status` will likely need to surface rollup/archive provenance later
- `task cancel` will need edge-case review once rolled-up archive semantics exist

## Recommended Next Work

1. Fix existing parent/descendant lifecycle mismatches before implementing rollup itself.
2. Add spec-level tests for descendant closure and later for descendant-before-parent rollup.
3. Keep the first rollup implementation thin over native `jj` graph operations.
4. Add only the minimum durable provenance state needed to preserve the task-first contract.
