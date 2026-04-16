---
name: kimura-task-graph-design
description: Use when a large migration, benchmark, or multi-phase implementation needs the kimura task tree frozen up front with real dependencies, context, guidance, and acceptance before workers launch.
---

# kimura Task Graph Design

Use this skill before launching work when the task is too large for ad hoc
decomposition.

This skill is for shaping the task graph itself:
- freeze the run plan up front
- define the dependency DAG
- enrich task files with enough context to run mostly hands-off
- only then start parallel worker sessions

Do not use this skill for ordinary single-task coding work.

## When to use it

Use this skill when one or more of these are true:

- the run is a benchmark, migration, rewrite, or other high-cost one-shot
- the work naturally spans multiple parent phases
- tasks should run in parallel only after prerequisite parents are accepted
- the current tasks have only titles or vague descriptions
- reviewers will need explicit acceptance bars per task rather than vague “looks good” review

## Goal

Produce a task tree that can carry the run without constant handholding.

At the end of this design pass, each task should have:
- a clear purpose
- real `planned_work`
- high-signal `context.refs`
- concrete `context.guidance`
- explicit `depends_on`
- acceptance items that give review something objective to enforce

## Workflow

1. Freeze the run contract first.

Use the benchmark brief, sprint plan, PRD, or migration brief as the stable
source for:
- in-scope
- out-of-scope
- parent phases
- acceptance standard

Do not start by launching child tasks.

2. Shape the tree from parents to children.

Create:
- a small number of parent tasks that reflect major phases
- child tasks that are seam-owned, not random file chunks

Prefer phases like:
- recontract
- rearchitect
- migrate substrate
- validate and converge

3. Encode real dependencies.

Use `depends_on` to express true gating.

Typical pattern:
- Parent 1 children unblock Parent 2
- Parent 2 children freeze seams before migration children begin
- later convergence/validation depends on accepted migration parents

Do not fake parallelism by starting tasks whose prerequisite decisions are not
accepted yet.

4. Enrich every task before launch.

For each task, define:
- `description`: one paragraph on the purpose of the task
- `planned_work`: 2–4 concrete deliverables
- `context.refs`: only the files or dirs that truly guide the task
- `context.guidance`: the important warnings and boundaries for this task

Good guidance is task-specific. It should say things like:
- what not to collapse together
- what ownership boundary must be preserved
- which contract surface is authoritative
- whether this task is substrate, product contract, migration, or validation

5. Add acceptance items deliberately.

Use acceptance items so review has a real bar.

Default pattern for large migration tasks:
- one review acceptance item with a narrow, task-specific description

Use check items only when there is already a clear command-boundary verify to
run. Do not invent weak checks just to populate the field.

6. Sanity-check representative tasks before launching workers.

Before starting work:
- inspect the root task
- inspect one parent task
- inspect a few representative child tasks across different phases

Look for:
- missing deps
- duplicate scope
- overbroad refs
- vague guidance
- acceptance that says nothing

If the tree still feels undercontextualized, stop and enrich it before launch.

## Design rules

- Prefer seam ownership over file ownership.
- Prefer task-specific refs over noisy repo-wide reference bundles.
- Do not put process chatter into task guidance.
- Do not use parent tasks as catch-all implementation buckets.
- Keep the task graph stable once work begins; clarify acceptance only when necessary.
- If a task cannot be reviewed honestly from its current description and acceptance, it is not ready to launch.

## Anti-patterns

Avoid these:

- launching workers while task files still contain placeholder context
- flat 20+ task lists with no parent structure
- broad repo refs attached to every task
- “review manually” as the only acceptance wording everywhere
- using tasks to discover the plan instead of expressing the plan

## Output standard

A good graph-design pass leaves behind:
- a stable root task
- parent tasks with meaningful phase boundaries
- child tasks with real dependencies
- representative task files that can be handed to workers with minimal follow-up

If you still need to explain the run in chat more than the tasks explain it on
disk, the graph is not designed well enough yet.
