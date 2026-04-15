/**
@module KIMURA.TESTS.QUALITY_TAG_RELEASE
Local release publication flow tests.
*/
// @fileimplements KIMURA.TESTS.QUALITY_TAG_RELEASE
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

static RELEASE_MOCK_LOG_COUNTER: AtomicU64 = AtomicU64::new(0);

struct ReleaseTagExecution {
    output: Output,
    mock_log: Vec<Value>,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("src/cli manifest dir should have a repo root ancestor")
        .to_path_buf()
}

fn current_python_executable() -> String {
    let output = Command::new("python3")
        .arg("-c")
        .arg("import sys; print(sys.executable)")
        .current_dir(repo_root())
        .output()
        .expect("python executable probe should run");
    assert!(output.status.success());
    String::from_utf8(output.stdout)
        .expect("python executable should be utf-8")
        .trim()
        .to_string()
}

fn current_package_version() -> String {
    let cargo_toml = fs::read_to_string(repo_root().join("src/cli/Cargo.toml"))
        .expect("Cargo.toml should be readable");
    let parsed: toml::Value = toml::from_str(&cargo_toml).expect("Cargo.toml should parse");
    parsed["package"]["version"]
        .as_str()
        .expect("Cargo.toml should contain a package.version")
        .to_string()
}

fn release_tag_command_output(version: &str, extra_args: &[&str]) -> Output {
    let mut command = Command::new("python3");
    command
        .arg("scripts/tag-release.py")
        .arg(version)
        .args(extra_args)
        .arg("--allow-existing-tag")
        .arg("--dry-run")
        .current_dir(repo_root());
    command.output().expect("tag release script should run")
}

fn release_tag_dry_run(version: &str, extra_args: &[&str]) -> Value {
    let output = release_tag_command_output(version, extra_args);
    assert!(
        output.status.success(),
        "stdout:\n{}\n\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("tag dry-run output should be valid json")
}

fn release_rehearsal_dry_run() -> Value {
    let output = Command::new("python3")
        .arg("scripts/rehearse-release.py")
        .current_dir(repo_root())
        .output()
        .expect("release rehearsal script should run");
    assert!(
        output.status.success(),
        "stdout:\n{}\n\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("rehearsal output should be valid json")
}

fn release_mock_log_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos();
    let counter = RELEASE_MOCK_LOG_COUNTER.fetch_add(1, Ordering::Relaxed);
    repo_root().join(format!(
        ".tmp-release-mock-log-{}-{nanos}-{counter}",
        std::process::id()
    ))
}

fn read_release_tag_mock_log(path: &PathBuf) -> Vec<Value> {
    if !path.exists() {
        return Vec::new();
    }
    fs::read_to_string(path)
        .expect("release mock log should be readable")
        .lines()
        .map(|line| serde_json::from_str(line).expect("release mock log line should be valid json"))
        .collect()
}

fn release_tag_live_output(version: &str, extra_args: &[&str]) -> ReleaseTagExecution {
    let log_path = release_mock_log_path();
    let mut command = Command::new("python3");
    command
        .arg("scripts/tag-release.py")
        .arg(version)
        .args(extra_args)
        .arg("--allow-existing-tag")
        .arg("--allow-mock-publish")
        .current_dir(repo_root())
        .env("KIMURA_RELEASE_MOCK_LOG_PATH", &log_path);
    let output = command.output().expect("tag release script should run");
    let mock_log = read_release_tag_mock_log(&log_path);
    let _ = fs::remove_file(log_path);
    ReleaseTagExecution { output, mock_log }
}

fn release_tag_live_output_with_input(
    version: &str,
    extra_args: &[&str],
    input: &str,
) -> ReleaseTagExecution {
    let log_path = release_mock_log_path();
    let mut command = Command::new("python3");
    command
        .arg("scripts/tag-release.py")
        .arg(version)
        .args(extra_args)
        .arg("--allow-existing-tag")
        .arg("--allow-mock-publish")
        .current_dir(repo_root())
        .env("KIMURA_RELEASE_MOCK_LOG_PATH", &log_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = command.spawn().expect("tag release script should run");
    child
        .stdin
        .as_mut()
        .expect("stdin should be piped")
        .write_all(input.as_bytes())
        .expect("release prompt input should be written");
    let _ = child.stdin.take();
    let output = child
        .wait_with_output()
        .expect("tag release output should be captured");
    let mock_log = read_release_tag_mock_log(&log_path);
    let _ = fs::remove_file(log_path);
    ReleaseTagExecution { output, mock_log }
}

// @verifies DISTRIBUTION.RELEASE_FLOW.DRY_RUN
#[test]
fn release_tag_dry_run_lists_checklist_and_publication_commands() {
    let version = current_package_version();
    let payload = release_tag_dry_run(&version, &[]);
    let revision = payload["revision"].clone();

    assert_eq!(payload["tag"], Value::String(format!("v{version}")));
    assert!(
        payload["revision"]
            .as_str()
            .is_some_and(|value| !value.is_empty()),
        "revision should be a non-empty string"
    );
    assert_eq!(
        payload["checklist"]
            .as_array()
            .expect("checklist should be an array")
            .len(),
        3
    );
    let checklist = payload["checklist"]
        .as_array()
        .expect("checklist should be an array");
    let checklist_ids: Vec<_> = checklist
        .iter()
        .map(|entry| {
            entry["id"]
                .as_str()
                .expect("checklist id should be a string")
        })
        .collect();
    assert_eq!(
        checklist_ids,
        vec!["rust_release_review", "readme", "release_notes"]
    );
    assert_eq!(
        payload["bookmark_command"]
            .as_array()
            .expect("bookmark_command should be an array"),
        &vec![
            Value::String("jj".to_string()),
            Value::String("bookmark".to_string()),
            Value::String("set".to_string()),
            Value::String("main".to_string()),
            Value::String("-r".to_string()),
            revision.clone(),
        ]
    );
    assert_eq!(
        payload["tag_command"]
            .as_array()
            .expect("tag_command should be an array"),
        &vec![
            Value::String("jj".to_string()),
            Value::String("tag".to_string()),
            Value::String("set".to_string()),
            Value::String(format!("v{version}")),
            Value::String("-r".to_string()),
            revision,
        ]
    );
    assert_eq!(
        payload["push_main_command"]
            .as_array()
            .expect("push_main_command should be an array"),
        &vec![
            Value::String("jj".to_string()),
            Value::String("git".to_string()),
            Value::String("push".to_string()),
            Value::String("--bookmark".to_string()),
            Value::String("main".to_string()),
        ]
    );
    assert_eq!(
        payload["push_tag_command"]
            .as_array()
            .expect("push_tag_command should be an array"),
        &vec![
            Value::String("git".to_string()),
            Value::String("push".to_string()),
            Value::String("origin".to_string()),
            Value::String(format!("refs/tags/v{version}")),
        ]
    );
    assert_eq!(
        payload["update_homebrew_formula_command"]
            .as_array()
            .expect("update_homebrew_formula_command should be an array"),
        &vec![
            Value::String(current_python_executable()),
            Value::String(
                repo_root()
                    .join("scripts/update-homebrew-formula.py")
                    .display()
                    .to_string(),
            ),
        ]
    );
}

// @verifies DISTRIBUTION.RELEASE_FLOW.CONFIRMS_MANUAL_RELEASE_REVIEW
#[test]
fn release_tag_dry_run_includes_manual_release_review_confirmation() {
    let version = current_package_version();
    let payload = release_tag_dry_run(&version, &[]);
    let checklist = payload["checklist"]
        .as_array()
        .expect("checklist should be an array");
    assert!(
        checklist.iter().any(|item| {
            item["id"] == "rust_release_review"
                && item["prompt"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("review-rust-release-style.py")
        }),
        "checklist should include explicit manual release review confirmation"
    );
}

// @verifies DISTRIBUTION.RELEASE_FLOW.CHECKLIST
#[test]
fn release_tag_script_aborts_when_checklist_answer_is_no() {
    let version = current_package_version();
    let execution = release_tag_live_output_with_input(&version, &[], "n\n");
    let output = execution.output;
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("aborted release publishing"),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(execution.mock_log.is_empty());
}

// @verifies DISTRIBUTION.RELEASE_FLOW.CHECKLIST
#[test]
fn release_tag_script_aborts_cleanly_when_checklist_has_no_input() {
    let version = current_package_version();
    let execution = release_tag_live_output(&version, &[]);
    let output = execution.output;
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("interactive release checklist is unavailable"),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("--skip-checklist"),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(execution.mock_log.is_empty());
}

// @verifies DISTRIBUTION.RELEASE_FLOW.SKIP_CHECKLIST_BYPASSES_CHECKLIST
#[test]
fn release_tag_script_skip_checklist_bypasses_checklist_and_runs_publication_steps() {
    let version = current_package_version();
    let execution = release_tag_live_output(&version, &["--skip-checklist"]);
    let output = execution.output;
    assert!(output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stdout).contains(&format!("Published release v{version}"))
    );
    let labels: Vec<_> = execution
        .mock_log
        .iter()
        .map(|entry| entry["label"].as_str().expect("label should be a string"))
        .collect();
    assert_eq!(
        labels,
        vec![
            "bookmark_main",
            "set_tag",
            "push_main",
            "push_tag",
            "verify_github_release",
            "update_homebrew_formula",
            "verify_homebrew_formula",
        ]
    );
}

// @verifies DISTRIBUTION.RELEASE_FLOW.PUSHES_MAIN_AND_TAG
#[test]
fn release_tag_dry_run_pushes_main_bookmark_and_release_tag() {
    let version = current_package_version();
    let payload = release_tag_dry_run(&version, &[]);
    assert_eq!(
        payload["push_main_command"]
            .as_array()
            .expect("push_main_command should be an array"),
        &vec![
            Value::String("jj".to_string()),
            Value::String("git".to_string()),
            Value::String("push".to_string()),
            Value::String("--bookmark".to_string()),
            Value::String("main".to_string()),
        ]
    );
    assert_eq!(
        payload["push_tag_command"]
            .as_array()
            .expect("push_tag_command should be an array"),
        &vec![
            Value::String("git".to_string()),
            Value::String("push".to_string()),
            Value::String("origin".to_string()),
            Value::String(format!("refs/tags/v{version}")),
        ]
    );
}

// @verifies DISTRIBUTION.RELEASE_FLOW.VERIFIES_GITHUB_RELEASE
#[test]
fn release_tag_dry_run_includes_github_release_verification_step() {
    let version = current_package_version();
    let payload = release_tag_dry_run(&version, &[]);
    assert_eq!(
        payload["verify_github_release_command"]
            .as_array()
            .expect("verify_github_release_command should be an array"),
        &vec![
            Value::String("bash".to_string()),
            Value::String(
                repo_root()
                    .join("scripts/verify-github-release-published.sh")
                    .display()
                    .to_string(),
            ),
        ]
    );
}

// @verifies DISTRIBUTION.RELEASE_FLOW.UPDATES_HOMEBREW
#[test]
fn release_tag_dry_run_includes_homebrew_update_and_verification_steps() {
    let version = current_package_version();
    let payload = release_tag_dry_run(&version, &[]);
    assert_eq!(
        payload["update_homebrew_formula_command"]
            .as_array()
            .expect("update_homebrew_formula_command should be an array"),
        &vec![
            Value::String(current_python_executable()),
            Value::String(
                repo_root()
                    .join("scripts/update-homebrew-formula.py")
                    .display()
                    .to_string(),
            ),
        ]
    );
    assert_eq!(
        payload["verify_homebrew_formula_command"]
            .as_array()
            .expect("verify_homebrew_formula_command should be an array"),
        &vec![
            Value::String("bash".to_string()),
            Value::String(
                repo_root()
                    .join("scripts/verify-homebrew-formula.sh")
                    .display()
                    .to_string(),
            ),
        ]
    );
}

// @verifies DISTRIBUTION.RELEASE_FLOW.MATCHES_MANIFEST_VERSION
#[test]
fn release_tag_script_requires_requested_tag_to_match_manifest_version() {
    let output = release_tag_command_output("0.1.1", &[]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("does not match Cargo.toml version"),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

// @verifies DISTRIBUTION.RELEASE_FLOW.REHEARSAL
#[test]
fn release_rehearsal_reports_destinations_tools_and_release_plan() {
    let version = current_package_version();
    let payload = release_rehearsal_dry_run();

    assert_eq!(payload["version"], Value::String(version.clone()));
    assert_eq!(payload["tag"], Value::String(format!("v{version}")));
    assert_eq!(
        payload["github_repository"],
        Value::String("lableaks/kimura".to_string())
    );
    assert_eq!(
        payload["homebrew_tap_repository"],
        Value::String("lableaks/homebrew-tap".to_string())
    );
    assert_eq!(
        payload["homebrew_formula_path"],
        Value::String("kimura.rb".to_string())
    );

    let required_tools = payload["required_tools"]
        .as_array()
        .expect("required_tools should be an array");
    let tool_names: Vec<_> = required_tools
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name should be a string"))
        .collect();
    assert_eq!(tool_names, vec!["python3", "jj", "gh", "bash"]);

    let required_files = payload["required_files"]
        .as_array()
        .expect("required_files should be an array");
    assert!(required_files
        .iter()
        .all(|item| item["exists"] == Value::Bool(true)));

    let release_plan = payload["release_plan"]
        .as_object()
        .expect("release_plan should be an object");
    assert_eq!(
        release_plan.get("tag"),
        Some(&Value::String(format!("v{version}")))
    );
    assert!(release_plan.contains_key("push_main_command"));
    assert!(release_plan.contains_key("push_tag_command"));
    assert!(release_plan.contains_key("verify_github_release_command"));
    assert!(release_plan.contains_key("verify_homebrew_formula_command"));
}
