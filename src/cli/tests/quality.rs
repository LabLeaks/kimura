/**
@module KIMURA.TESTS.QUALITY
Integration tests that verify pinned quality-tooling behavior and repository quality guardrails.
*/
// @fileimplements KIMURA.TESTS.QUALITY
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("src/cli manifest dir should have a repo root ancestor")
        .to_path_buf()
}

fn clippy_script() -> String {
    fs::read_to_string(repo_root().join("scripts").join("verify-rust-clippy.sh"))
        .expect("clippy verification script should be readable")
}

// @verifies QUALITY.RUST.CLIPPY.PINNED_FLAGS
#[test]
fn pinned_clippy_contract_passes() {
    let root = repo_root();
    let output = Command::new("bash")
        .arg("scripts/verify-rust-clippy.sh")
        .current_dir(&root)
        .output()
        .expect("clippy verification script should run");

    assert!(
        output.status.success(),
        "stdout:\n{}\n\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// @verifies QUALITY.RUST.CLIPPY.PINNED_FLAGS.MISE_EXEC
#[test]
fn clippy_script_uses_mise_exec() {
    let script = clippy_script();
    assert!(script.contains("mise exec rust@stable --"));
}

// @verifies QUALITY.RUST.CLIPPY.PINNED_FLAGS.CARGO_CLIPPY
#[test]
fn clippy_script_invokes_cargo_clippy() {
    let script = clippy_script();
    assert!(script.contains("cargo clippy"));
}

// @verifies QUALITY.RUST.CLIPPY.PINNED_FLAGS.ALL_TARGETS
#[test]
fn clippy_script_passes_all_targets() {
    let script = clippy_script();
    assert!(script.contains("--all-targets"));
}

// @verifies QUALITY.RUST.CLIPPY.PINNED_FLAGS.ALL_FEATURES
#[test]
fn clippy_script_passes_all_features() {
    let script = clippy_script();
    assert!(script.contains("--all-features"));
}

// @verifies QUALITY.RUST.CLIPPY.PINNED_FLAGS.DENY_WARNINGS
#[test]
fn clippy_script_denies_warnings() {
    let script = clippy_script();
    assert!(script.contains("-- -D warnings"));
}
