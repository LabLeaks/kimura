/**
@module KIMURA.TESTS.DISTRIBUTION
Distribution and release-asset integration tests.
*/
// @fileimplements KIMURA.TESTS.DISTRIBUTION
use std::path::PathBuf;
use std::process::Command;
use std::{fs, path::Path};

use serde_json::Value;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("src/cli manifest dir should have a repo root ancestor")
        .to_path_buf()
}

fn read_repo_file(path: impl AsRef<Path>) -> String {
    fs::read_to_string(repo_root().join(path)).expect("repo file should be readable")
}

fn cargo_metadata() -> Value {
    let output = Command::new("mise")
        .args([
            "exec",
            "--",
            "cargo",
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
        ])
        .current_dir(repo_root())
        .output()
        .expect("cargo metadata should run");

    assert!(
        output.status.success(),
        "stdout:\n{}\n\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    serde_json::from_slice(&output.stdout).expect("cargo metadata output should be valid json")
}

fn release_assets() -> Value {
    serde_json::from_str(include_str!("../../../scripts/release-assets.json"))
        .expect("release assets json should be valid")
}

fn package_metadata() -> Value {
    cargo_metadata()["packages"]
        .as_array()
        .expect("packages should be an array")
        .iter()
        .find(|package| package["name"].as_str() == Some("kimura"))
        .cloned()
        .expect("cargo metadata should include the kimura package")
}

fn dist_command() -> Command {
    let mut command = Command::new("mise");
    command.args(["exec", "--", "dist"]);
    command.current_dir(repo_root());
    command
}

fn dist_manifest() -> Value {
    let package = package_metadata();
    let version = package["version"]
        .as_str()
        .expect("package version should be a string");

    let output = dist_command()
        .args([
            "manifest",
            "--artifacts=all",
            "--output-format=json",
            "--no-local-paths",
            "--tag",
            &format!("v{version}"),
            "--allow-dirty",
        ])
        .output()
        .expect("dist manifest should run");

    assert!(
        output.status.success(),
        "stdout:\n{}\n\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    serde_json::from_slice(&output.stdout).expect("dist manifest output should be valid json")
}

// @verifies DISTRIBUTION.PACKAGE.CARGO_PACKAGE_NAME
#[test]
fn cargo_package_name_is_kimura() {
    let package = package_metadata();
    let package_name = package["name"]
        .as_str()
        .expect("package name should be a string");
    assert_eq!(package_name, "kimura");
}

// @verifies DISTRIBUTION.PACKAGE.BINARY_NAME
#[test]
fn cargo_package_installs_kimura_binary() {
    let package = package_metadata();
    let targets = package["targets"]
        .as_array()
        .expect("targets should be an array");

    let has_kimura_bin = targets.iter().any(|target| {
        target["name"].as_str() == Some("kimura")
            && target["kind"]
                .as_array()
                .map(|kinds| kinds.iter().any(|kind| kind.as_str() == Some("bin")))
                .unwrap_or(false)
    });

    assert!(
        has_kimura_bin,
        "cargo metadata should expose a `kimura` binary target"
    );
}

// @verifies DISTRIBUTION.GITHUB_RELEASES.REPOSITORY_URL
#[test]
fn github_release_repository_url_is_declared() {
    let package = package_metadata();
    let repository = package["repository"]
        .as_str()
        .expect("repository should be a string");
    assert_eq!(repository, "https://github.com/LabLeaks/kimura");
}

// @verifies DISTRIBUTION.GITHUB_RELEASES.WORKFLOW
#[test]
fn github_release_workflow_is_committed_and_in_sync() {
    assert!(
        repo_root().join(".github/workflows/release.yml").is_file(),
        "release workflow should be committed"
    );
    let workflow = read_repo_file(".github/workflows/release.yml");
    assert!(workflow.contains("tags:\n      - '**[0-9]+.[0-9]+.[0-9]+*'"));
    assert!(workflow.contains("dist host"));

    let package = package_metadata();
    let version = package["version"]
        .as_str()
        .expect("package version should be a string");
    let output = dist_command()
        .args([
            "host",
            "--steps=create",
            "--tag",
            &format!("v{version}"),
            "--output-format=json",
            "--allow-dirty",
        ])
        .output()
        .expect("dist host --steps=create should run");

    assert!(
        output.status.success(),
        "stdout:\n{}\n\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// @verifies DISTRIBUTION.GITHUB_RELEASES.ARCHIVES
#[test]
fn github_release_plan_contains_versioned_archives() {
    let manifest = dist_manifest();
    let artifacts = manifest["artifacts"]
        .as_object()
        .expect("artifacts should be an object");

    let release_archives: Vec<_> = artifacts
        .values()
        .filter(|artifact| artifact["kind"].as_str() == Some("executable-zip"))
        .collect();

    let mut archive_names: Vec<_> = release_archives
        .iter()
        .map(|archive| {
            archive["name"]
                .as_str()
                .expect("archive name should be a string")
        })
        .collect();
    archive_names.sort_unstable();

    let release_assets = release_assets();
    let mut expected_archive_names: Vec<_> = release_assets["archives"]
        .as_array()
        .expect("archives should be an array")
        .iter()
        .map(|archive| archive.as_str().expect("archive should be a string"))
        .collect();
    expected_archive_names.sort_unstable();

    assert_eq!(archive_names, expected_archive_names);

    for archive in release_archives {
        let name = archive["name"]
            .as_str()
            .expect("archive name should be a string");
        let assets = archive["assets"]
            .as_array()
            .expect("archive assets should be an array");
        assert!(
            name.starts_with("kimura-"),
            "archive name should use the kimura identity: {name}"
        );
        assert!(
            assets
                .iter()
                .any(|asset| asset["kind"].as_str() == Some("executable")),
            "archive should include the kimura executable: {name}"
        );
    }
}

// @verifies DISTRIBUTION.GITHUB_RELEASES.CHECKSUMS
#[test]
fn github_release_plan_contains_checksums_for_archives() {
    let manifest = dist_manifest();
    let artifacts = manifest["artifacts"]
        .as_object()
        .expect("artifacts should be an object");
    let release_assets = release_assets();

    assert!(
        artifacts
            .get("sha256.sum")
            .and_then(|artifact| artifact["kind"].as_str())
            == Some("unified-checksum"),
        "dist manifest should define a unified checksum artifact"
    );

    for artifact in artifacts.values() {
        if artifact["kind"].as_str() == Some("executable-zip") {
            let checksum_name = artifact["checksum"]
                .as_str()
                .expect("archive should declare a checksum artifact");
            assert!(
                artifacts
                    .get(checksum_name)
                    .and_then(|checksum| checksum["kind"].as_str())
                    == Some("checksum"),
                "archive checksum artifact should exist for {checksum_name}"
            );
        }
    }

    for archive_name in release_assets["archives"]
        .as_array()
        .expect("archives should be an array")
        .iter()
        .map(|archive| archive.as_str().expect("archive should be a string"))
    {
        let checksum_name = format!("{archive_name}.sha256");
        assert!(
            artifacts
                .get(&checksum_name)
                .and_then(|artifact| artifact["kind"].as_str())
                == Some("checksum"),
            "dist manifest should define checksum artifact {checksum_name}"
        );
    }
}

// @verifies DISTRIBUTION.HOMEBREW.TAP_REPOSITORY
#[test]
fn homebrew_automation_targets_expected_tap_and_formula() {
    let distribution = read_repo_file("scripts/distribution_module.py");
    let updater = read_repo_file("scripts/update-homebrew-formula.py");
    assert!(distribution.contains("GITHUB_REPOSITORY = \"LabLeaks/kimura\""));
    assert!(distribution.contains("HOMEBREW_TAP_REPOSITORY = \"LabLeaks/homebrew-tap\""));
    assert!(distribution.contains("HOMEBREW_FORMULA_PATH = \"Formula/kimura.rb\""));
    assert!(updater.contains("class Kimura < Formula"));
}

// @verifies DISTRIBUTION.HOMEBREW.REQUIRED_ARCHIVES
#[test]
fn homebrew_automation_requires_expected_archives() {
    let payload = release_assets();
    let mut required: Vec<_> = payload["homebrew_formula_archives"]
        .as_array()
        .expect("homebrew_formula_archives should be an array")
        .iter()
        .map(|item| item.as_str().expect("archive should be a string"))
        .collect();
    required.sort_unstable();
    assert_eq!(
        required,
        vec![
            "kimura-aarch64-apple-darwin.tar.xz",
            "kimura-aarch64-unknown-linux-gnu.tar.xz",
            "kimura-x86_64-apple-darwin.tar.xz",
            "kimura-x86_64-unknown-linux-gnu.tar.xz",
        ]
    );
}
