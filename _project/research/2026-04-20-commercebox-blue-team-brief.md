# Commercebox Blue-Team Benchmark Brief

## Purpose

This note defines the first serious blue-team benchmark `kimura` should use for ceiling and step-down comparisons.

The target is the PayPal `commercebox` CLI rewrite, not a toy app.

The benchmark is intentionally large. It is meant to stress:
- recontracting
- architecture cleanup
- workflow decomposition
- parallel task execution
- rollup and merge
- a major language and TUI migration

## Benchmark Target

The benchmark target is the `commercebox` CLI product boundary in:
- `/Users/gk/work/paypal/commercebox/cli`

The benchmark includes:
- full CLI recontracting onto `special`
- total CLI rearchitecture
- iterative `special` scan and fix work
- migration from Go plus Bubble Tea to TypeScript plus Ink
- preservation or intentional correction of the current CLI and TUI product behavior

The benchmark does not try to rewrite the entire monorepo.

## In Scope

- the CLI command surfaces documented in the current `commercebox` product contract
- the CLI-owned local state and runtime contract
- the TUI and console surfaces
- the embedded skills behavior owned by the CLI
- architecture/module work needed to make the TypeScript and Ink rewrite honest
- contract tests and command-boundary verification needed to prove the rewritten CLI

## Out Of Scope

- rewriting the storefront app itself
- major `sandbox-service` redesign beyond what the CLI contract strictly requires
- non-CLI monorepo cleanup that does not materially affect the CLI product boundary
- unrelated infrastructure work

## Workstreams

The benchmark should be decomposed into at least four concurrent workstreams.

### 1. Recontract

- migrate current CLI product truth from `_project/specs/` into `special`
- collapse contradictory or stale contract prose
- keep exact behavior in `special` claims
- keep rationale and migration notes out of the canonical contract

### 2. Rearchitect

- define the CLI module tree and ownership boundaries
- make auth, config, init planning, runtime or broker, webhook listen, skills, and TUI seams explicit
- keep architecture truth in the right structure rather than in product specs

### 3. Migrate To TypeScript And Ink

- replace Go plus Cobra plus Bubble Tea with TypeScript plus Ink
- preserve the CLI command surfaces and local artifact contracts
- keep the TUI in scope rather than reducing the benchmark to headless commands only

### 4. Validate Iteratively

- repeatedly run `special` scan and fix loops
- keep contract tests and command-boundary proofs current
- prove critical user journeys rather than only unit internals

## Acceptance Bar

A run counts as successful only if all of these are true:

- the CLI product contract is anchored in `special`
- the rewritten CLI is TypeScript plus Ink rather than mixed-language or partial-shell migration
- the TUI or console surfaces are present in the rewritten product boundary
- the important command surfaces remain usable and behaviorally coherent
- command-boundary verification exists for the critical flows
- the task graph exercises parallel work, review, rollup, and merge rather than a single serial sweep

## Benchmark Conditions

The intended comparison ladder is:

1. `gpt-5.4 + special + kimura`
2. `kimi-k2.6 + special + kimura`
3. `gemma-4-26b-a4b + special + kimura`
4. later step-down arms that remove supports, such as `special`-only, `kimura`-only, and baseline

For the open-worker runs:
- use OpenRouter-backed OpenCode as the worker harness

For the comparison shape:
- keep `gpt-5.4` available as the orchestrator and reviewer when worker strength is the variable being compared

## Evaluation Intent

This benchmark is not meant to be neutral across all coding tasks.

It is deliberately testing a contract-heavy CLI migration where:
- product spec quality matters
- architectural cleanup matters
- workflow decomposition matters
- multi-agent merge quality matters

That bias is acceptable because this is close to the kind of work `kimura` claims to improve.

## Task Shape

This benchmark should not be artificially compressed to twelve tasks.

It should be treated as a large task tree, likely in the twenty-plus task range, with:
- multiple long-running implementation tasks
- separate recontracting and architecture tasks
- explicit review tasks
- explicit rollup points

The exact task tree should be frozen before the first ceiling run so later model and support comparisons use the same work definition.
