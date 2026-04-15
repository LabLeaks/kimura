/**
@group QUALITY.RUST
Rust-specific implementation quality contracts.

@group QUALITY.RUST.CLIPPY
Kimura enforces strict Rust quality guidelines with a dedicated clippy verification.

@group QUALITY.RUST.RELEASE_REVIEW
Kimura enforces a local-only Rust release-review quality gate for implementation issues outside clippy's scope.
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
