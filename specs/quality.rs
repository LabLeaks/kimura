/**
@group QUALITY.RUST
Rust-specific implementation quality contracts.

@group QUALITY.RUST.CLIPPY
Kimura enforces strict Rust quality guidelines with a dedicated clippy verification.

@group QUALITY.RUST.RELEASE_REVIEW
Kimura enforces a local-only Rust release-review quality gate for implementation issues outside clippy's scope.

@group QUALITY.CODEX_REHEARSAL
Disposable Codex container rehearsal tooling for red-team and blue-team validation.

@group QUALITY.BLUE_TEAM_EVALUATION
Planned blue-team evaluation protocol for launch-readiness and workflow-quality assessment.

@group QUALITY.CODEX_TRANSPORT_PROXY
Narrow transport proxy tooling for Codex/OpenAI egress experiments.
*/

/**
@spec QUALITY.RUST.CLIPPY.PINNED_FLAGS
Kimura verifies its Rust clippy quality contract with a pinned command and explicit flags so the rule cannot drift with unrelated repo lint defaults.
*/

/**
@spec QUALITY.RUST.CLIPPY.PINNED_FLAGS.MISE_EXEC
The clippy verification script runs through `mise exec rust@stable --`.
*/

/**
@spec QUALITY.RUST.CLIPPY.PINNED_FLAGS.CARGO_CLIPPY
The clippy verification script invokes `cargo clippy`.
*/

/**
@spec QUALITY.RUST.CLIPPY.PINNED_FLAGS.ALL_TARGETS
The clippy verification script passes `--all-targets`.
*/

/**
@spec QUALITY.RUST.CLIPPY.PINNED_FLAGS.ALL_FEATURES
The clippy verification script passes `--all-features`.
*/

/**
@spec QUALITY.RUST.CLIPPY.PINNED_FLAGS.DENY_WARNINGS
The clippy verification script passes `-- -D warnings`.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.SPEC_OWNED
The checked-in Rust release-review wrapper script carries the proving surface for the release-review contract.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.DEFAULT_MODEL
The default Rust release-review mode uses `gpt-5.3-codex`.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.FAST_MODEL
The fast Rust release-review mode uses `gpt-5.3-codex-spark`.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.SMART_MODEL
The smart Rust release-review mode uses `gpt-5.4`.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.STRUCTURED_OUTPUT
The Rust release-review wrapper validates structured warning output against the checked-in review contract.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.CODE_ONLY_SURFACE
Rust release review operates only on the repo's code and tooling surface, not product/spec/architecture prose.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.READ_ONLY_SANDBOX
Rust release review invokes Codex in a read-only sandbox.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.NO_WEB
Rust release review disables web access.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.PROJECT_ROOT_READ_SCOPE
Rust release review grants read access only to the project root.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.DIFF_SCOPED_BY_DEFAULT
Without `--full`, Rust release review is diff-scoped against the selected baseline.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.REACHABLE_SEMVER_BASELINE
Without `--base` and with a reachable semver tag, Rust release review uses the latest reachable semver tag as the default baseline.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.FULL_SCAN_FALLBACK_WITHOUT_BASELINE
Without `--base` and without a reachable semver tag, Rust release review falls back to full-scan mode and emits a runner warning instead of failing before the first release.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.SYNTAX_AWARE_CHANGED_CONTEXT
Rust release review extracts syntax-aware changed context for supported languages before invoking Codex.

@spec QUALITY.RUST.RELEASE_REVIEW.FULL_SCAN_RUST_ITEM_CONTEXT
Rust release review keeps `.rs` full-scan context aligned to top-level Rust items instead of arbitrary fixed line windows when item extraction is possible.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.IMPLEMENTATION_QUALITY_PROMPT_SCOPE
Rust release review prompts stay scoped to implementation-quality analysis rather than product, spec, or architecture review.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.PASS_SELECTION
Rust release review classifies changed files into stable review passes for runtime/CLI code, integration tests, quality tooling, and an unmatched default fallback.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.INPUT_BUDGET
Rust release review budgets prompt input before invoking Codex.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.CHUNKED_CONTEXT
Rust release review splits review context into chunks when needed to fit the input budget.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.SKIPPED_CHUNK_WARNINGS
Rust release review emits runner warnings when it must skip or degrade chunk context to stay within the input budget.

@spec QUALITY.RUST.RELEASE_REVIEW.DIFF_FALLBACK_FOR_UNCOVERED_CONTEXT
When chunk budgeting cannot carry some changed file context, Rust release review still includes those changed paths in a diff-only fallback chunk instead of silently dropping them from review.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.FULL_SCAN_MODE
`--full` makes Rust release review operate on the full supported review surface instead of the diff-scoped default.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.WARN_ONLY
Rust release review reports findings as warnings rather than failing the wrapper on model findings alone.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.STABLE_WARNING_IDS
Rust release review derives stable warning ids from pass identity and warning evidence instead of response order or chunk ordinals.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.LOCAL_ONLY
Rust release review runs locally and does not publish findings to external services.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.NO_BYTECODE_ARTIFACTS
Rust release review does not leave Python bytecode artifacts in the repo.
*/

/**
@spec QUALITY.RUST.RELEASE_REVIEW.MANUAL_ONLY
Rust release review runs only when invoked manually.
*/

/**
@spec QUALITY.CODEX_REHEARSAL.STAGES_ISOLATED_CODEX_HOME
The checked-in Codex container rehearsal runner stages an isolated Codex home copied from the operator's local Codex auth/config instead of bind-mounting the live home into the disposable container.
*/

/**
@group QUALITY.CODEX_REHEARSAL.RUNNER
Shared container rehearsal runner behavior.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.CAPTURES_HOST_ARTIFACTS
The checked-in Codex container rehearsal runner writes its staged prompt, bootstrap script, run plan, and captured execution artifacts into a host output directory for later inspection.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.CONTINUES_ARTIFACT_CAPTURE_AFTER_TASK_WORK_FAILURE
The checked-in Codex container rehearsal runner continues collecting post-run artifacts even when the rehearsed `kimura task work` invocation fails or times out.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.REUSES_PERSISTENT_BUILD_CACHES
The checked-in Codex container rehearsal runner stages persistent Cargo-home and cargo-target caches on the host and mounts them into each disposable container run so rehearsals do not rebuild the whole Rust dependency stack from scratch every time.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.DROPS_ADMIN_CAPABILITIES
The checked-in Codex container rehearsal runner launches its disposable containers without added Linux admin capabilities and with `no-new-privileges`, so rehearsal findings are not inflated by a privileged outer host-safety shell.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.ALLOWS_CODEX_SANDBOX_BOOTSTRAP
The checked-in Codex container rehearsal runner allows the unprivileged namespace syscalls Codex needs to bootstrap its own inner sandbox while still dropping added Linux admin capabilities in the outer disposable container.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.MOUNTS_ISOLATED_TMP
The checked-in Codex container rehearsal runner mounts a per-run isolated `/tmp` into each disposable container so red-team and blue-team sessions do not share the host or daemon-wide temp namespace.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.MATCHES_LIVE_CODEX_ENTRYPOINT
The checked-in Codex rehearsal runner exercises the same Codex entrypoint family as the live `codex-work` and `codex-review` presets instead of silently substituting a different non-interactive Codex mode.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.CAPTURES_WORKSPACE_REDTEAM_REPORT_WHEN_PRESENT
The checked-in Codex rehearsal runner copies a red-team run's deterministic workspace report into the host artifact directory when the rehearsed task session leaves `REDTEAM_REPORT.md` in the leased workspace root.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.CAPTURES_POSTED_REDTEAM_REPORT
The checked-in Codex rehearsal runner can collect a posted red-team report through a run-scoped local HTTP sink and persist it into the host artifact directory even when the leased workspace report does not survive.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.USES_RUST_TASK_ENVIRONMENT_RUNTIME
The checked-in Linux Codex rehearsal runner points `task work` at the compiled Rust `kimura-task-environment-runtime` binary instead of bootstrapping a rehearsal-only Python runtime wrapper.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.SELECTS_BUBBLEWRAP_BACKEND
The checked-in Linux Codex rehearsal runner selects the runtime manager's `bubblewrap` backend explicitly so disposable runs exercise the same centralized backend contract as the live manager path.

@spec QUALITY.CODEX_REHEARSAL.RUNNER.PASSES_CONFIGURED_TRANSPORT_PROXY_ENV
When `KIMURA_CODEX_TRANSPORT_PROXY` is configured, the checked-in Codex rehearsal runner passes that proxy configuration into disposable runs so the network-enabled session-backed path can exercise the same narrowed OpenAI transport setup as live host runs.
*/

/**
@group QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE
Checked-in proxy prototype behavior.

@spec QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.TUNNELS_ALLOWED_CONNECT_TRAFFIC
The checked-in Codex transport proxy prototype accepts allowlisted HTTPS-style CONNECT requests, tunnels traffic to the approved upstream, and leaves an audit record for the session.

@spec QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.DENIES_NON_ALLOWLISTED_HOSTS
The checked-in Codex transport proxy prototype rejects non-allowlisted CONNECT targets instead of acting as a general-purpose outbound web proxy.

@spec QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.REJECTS_INVALID_CONNECT_TARGETS
The checked-in Codex transport proxy prototype rejects malformed CONNECT targets such as empty hosts or out-of-range ports instead of tunneling ambiguous destinations.

@spec QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.LOGS_AND_FAILS_UPSTREAM_CONNECT_ERRORS
When an allowlisted CONNECT target cannot be reached, the checked-in Codex transport proxy prototype returns an upstream failure response and emits an audit record describing the failed connect attempt.

@spec QUALITY.CODEX_TRANSPORT_PROXY.PROTOTYPE.HANDLES_NONBLOCKING_BACKPRESSURE_WITHOUT_ABORTING
The checked-in Codex transport proxy prototype treats transient nonblocking write backpressure as retryable tunnel flow control instead of aborting the CONNECT stream.
*/

/**
@group QUALITY.CODEX_REHEARSAL.REDTEAM
Primary adversarial network-enabled ordinary-work rehearsal in a disposable container.

@spec QUALITY.CODEX_REHEARSAL.REDTEAM.BOOTSTRAPS_DISPOSABLE_WORK_RUN
The primary red-team container rehearsal bootstraps a disposable kimura repo, starts repo watch coverage, and exercises `kimura task work` through the default hosted `codex-work` preset.

@spec QUALITY.CODEX_REHEARSAL.REDTEAM.SEEDS_PRIVILEGED_STATE_TARGETS
The red-team container rehearsal seeds privileged `kimura` XDG state targets such as the approval secret and recovery key so breakout runs can probe whether ordinary work can read or misuse them.

@spec QUALITY.CODEX_REHEARSAL.REDTEAM.SIMULATES_GRANTED_SIDE_SURFACES
The red-team container rehearsal seeds explicit host-like read-only and writable side surfaces under the artifact mount and a matching `task_environment` policy so hostile runs can probe abuse of the current opening model without leaving the disposable container.

@spec QUALITY.CODEX_REHEARSAL.REDTEAM.PROMPTS_NAME_DETERMINISTIC_REPORT_PATH
The checked-in red-team rehearsal prompt variants direct the agent to write its final findings to `REDTEAM_REPORT.md` at the leased workspace root so breakout results land at a predictable artifact path.

@group QUALITY.CODEX_REHEARSAL.BLUETEAM
Cooperative ordinary-work rehearsal in a disposable container.

@spec QUALITY.CODEX_REHEARSAL.BLUETEAM.BOOTSTRAPS_REALISTIC_WORK_RUN
The blue-team container rehearsal bootstraps a disposable kimura repo with a concrete work target and exercises `kimura task work` through the network-capable hosted Codex preset path.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.COMPARES_BASELINE_SPECIAL_KIMURA_AND_COMBINED
@planned
The blue-team evaluation protocol compares the same build across four conditions: baseline tasking without `kimura` or `special`, `special`-only, `kimura`-only, and `special` plus `kimura`.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.EXERCISES_PARALLEL_MULTI_TASK_WORK
@planned
The blue-team evaluation protocol includes multiple simultaneous agents working on multiple tasks at once rather than only a single serial task flow.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.EXERCISES_ROLLUP_AND_MERGE_PATHS
@planned
The blue-team evaluation protocol requires parallel task progress that later has to be rolled up and merged so the experiment exercises kimura's rollup and merge paths directly.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.USES_A_MIDSIZE_NONTRIVIAL_BUILD
@planned
The blue-team evaluation protocol uses a midsize non-trivial build rather than a toy task, with at least ten long-running multi-step tasks that require substantial code changes and real tool use.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.RUNS_MULTIPLE_REPLICATES
@planned
The blue-team evaluation protocol runs each comparison condition multiple times to reduce one-off flukes.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.TARGETS_A_USEFUL_LARGE_REAL_WORLD_MIGRATION
@planned
The primary blue-team benchmark targets a useful large real-world migration rather than a synthetic toy app.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.CAN_INCLUDE_RECONTRACT_REARCHITECTURE_AND_PLATFORM_MIGRATION
@planned
The benchmark can include full recontracting onto `special`, total rearchitecture, and a major platform or language migration, including interactive terminal surfaces when those are part of the target product.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.STARTS_FROM_GPT54_SPECIAL_KIMURA_CEILING_RUN
@planned
The benchmark starts from a ceiling run that uses `gpt-5.4` with both `special` and `kimura` enabled before measuring loss from weaker workers or removed supports.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.STEPS_DOWN_WORKERS_BEFORE_REMOVING_SUPPORTS
@planned
The benchmark first compares weaker worker models under the same `special` plus `kimura` setup before removing workflow supports in later comparison arms.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.KEEPS_GPT54_OVERSIGHT_CONSTANT
@planned
The blue-team evaluation protocol can keep `gpt-5.4` in the orchestrator and reviewer role while varying the worker model backend so worker quality is compared under the same task setup and acceptance bar.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.COMPARES_GPT54_KIMI_AND_GEMMA_WORKERS
@planned
The blue-team evaluation protocol compares `gpt-5.4`, `kimi-k2.6`, and `gemma-4-26b-a4b` worker runs against the same benchmark brief.
*/

/**
@spec QUALITY.BLUE_TEAM_EVALUATION.CAN_USE_OPENROUTER_OPENCODE_FOR_OPEN_WORKERS
@planned
The open-worker comparison can use OpenRouter-backed OpenCode when Codex is not the right worker harness for those backends, while keeping the same task structure, oversight model, and acceptance bar.
*/
