/**
@group QUALITY.RUST
Rust-specific implementation quality contracts.

@group QUALITY.RUST.CLIPPY
Kimura enforces strict Rust quality guidelines with a dedicated clippy verification.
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
@spec QUALITY.RUST.CLIPPY.SPEC_OWNED
Kimura keeps the clippy verification command owned by the related spec instead of relying on implicit repo-wide lint defaults.
*/
