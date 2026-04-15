/**
@module KIMURA.TESTS.QUALITY_RELEASE_REVIEW
Integration tests that verify the Rust release-review quality wrapper and its checked contract.
*/
// @fileimplements KIMURA.TESTS.QUALITY_RELEASE_REVIEW
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

static TEMP_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("src/cli manifest dir should have a repo root ancestor")
        .to_path_buf()
}

fn release_review_script() -> String {
    fs::read_to_string(
        repo_root()
            .join("scripts")
            .join("review-rust-release-style.py"),
    )
    .expect("release review script should be readable")
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let suffix = TEMP_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("kimura-{label}-{nanos}-{suffix}"));
    fs::create_dir_all(&path).expect("temp dir should be creatable");
    path
}

fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) {
    fs::create_dir_all(dst).expect("target directory should be creatable");
    for entry in fs::read_dir(src).expect("source directory should be readable") {
        let entry = entry.expect("directory entry should be readable");
        let file_type = entry.file_type().expect("file type should be readable");
        let target = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("file copy should succeed");
        }
    }
}

fn write_file(root: &std::path::Path, relative_path: &str, contents: &str) {
    let path = root.join(relative_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("parent directory should be creatable");
    }
    fs::write(path, contents).expect("file write should succeed");
}

fn git(root: &std::path::Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("git command should run");
    assert!(
        output.status.success(),
        "git {:?} failed\nstdout:\n{}\n\nstderr:\n{}",
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn sample_review_repo() -> PathBuf {
    let root = unique_temp_dir("release-review-repo");
    copy_dir_all(&repo_root().join("scripts"), &root.join("scripts"));
    fs::create_dir_all(root.join("src/cli/src")).expect("src dir should be creatable");
    fs::create_dir_all(root.join("src/cli/tests")).expect("test dir should be creatable");
    fs::create_dir_all(root.join("specs")).expect("specs dir should be creatable");
    fs::create_dir_all(root.join("_project")).expect("project dir should be creatable");
    fs::copy(
        repo_root().join("src/cli/Cargo.toml"),
        root.join("src/cli/Cargo.toml"),
    )
    .expect("Cargo.toml should copy");

    write_file(
        &root,
        "src/cli/src/main.rs",
        "fn alpha() {\n    println!(\"alpha\");\n}\n",
    );
    write_file(
        &root,
        "src/cli/tests/sample.rs",
        "#[test]\nfn smoke() {\n    assert!(true);\n}\n",
    );
    write_file(&root, "README.md", "# sample\n");
    write_file(
        &root,
        "specs/quality.rs",
        "// docs should stay out of review scope\n",
    );
    write_file(&root, "_project/note.md", "# note\n");

    git(&root, &["init"]);
    git(&root, &["config", "user.email", "kimura@example.com"]);
    git(&root, &["config", "user.name", "Kimura Test"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-m", "initial"]);

    write_file(
        &root,
        "src/cli/src/main.rs",
        "fn alpha() {\n    println!(\"alpha\");\n}\n\nfn beta() {\n    println!(\"beta\");\n}\n",
    );
    git(&root, &["add", "src/cli/src/main.rs"]);
    git(&root, &["commit", "-m", "second"]);

    root
}

fn sample_review_repo_with_semver_tag() -> PathBuf {
    let root = sample_review_repo();
    git(&root, &["tag", "v0.0.1", "HEAD~1"]);
    root
}

fn workflow_files() -> Vec<PathBuf> {
    let workflow_root = repo_root().join(".github").join("workflows");
    let Ok(entries) = fs::read_dir(workflow_root) else {
        return Vec::new();
    };
    entries
        .map(|entry| entry.expect("workflow entry should be readable").path())
        .filter(|path| {
            matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("yml" | "yaml")
            )
        })
        .collect()
}

fn release_review_schema() -> Value {
    serde_json::from_str(
        &fs::read_to_string(
            repo_root()
                .join("scripts")
                .join("rust-release-review.schema.json"),
        )
        .expect("release review schema should be readable"),
    )
    .expect("release review schema should be valid json")
}

fn release_review_dry_run_in(root: &std::path::Path, args: &[&str]) -> Value {
    let output = Command::new("python3")
        .arg("scripts/review-rust-release-style.py")
        .args(args)
        .arg("--dry-run")
        .current_dir(root)
        .output()
        .expect("release review dry-run should run");
    assert!(
        output.status.success(),
        "stdout:\n{}\n\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("dry-run output should be valid json")
}

fn python_helper(script: &str, args: &[&str]) -> Value {
    let output = Command::new("python3")
        .arg("-c")
        .arg(script)
        .arg(repo_root())
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("python helper should run");
    assert!(
        output.status.success(),
        "stdout:\n{}\n\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("helper output should be valid json")
}

fn validate_response_shape_ok(payload: &str) -> Value {
    let script = r#"
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
spec = importlib.util.spec_from_file_location(
    "release_review_contract", root / "scripts" / "release_review_contract.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
payload = json.loads(sys.argv[2])
print(json.dumps(module.validate_review_payload(payload, subject="review response")))
"#;
    python_helper(script, &[payload])
}

fn validate_response_shape_err(payload: &str) -> String {
    let script = r#"
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
spec = importlib.util.spec_from_file_location(
    "release_review_contract", root / "scripts" / "release_review_contract.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
payload = json.loads(sys.argv[2])
module.validate_review_payload(payload, subject="review response")
"#;
    let output = Command::new("python3")
        .arg("-c")
        .arg(script)
        .arg(repo_root())
        .arg(payload)
        .current_dir(repo_root())
        .output()
        .expect("validator helper should run");
    assert!(!output.status.success(), "validator unexpectedly succeeded");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn release_review_extract_context_ranges(path: &str, content: &str, start: i64, end: i64) -> Value {
    let script = r#"
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
spec = importlib.util.spec_from_file_location(
    "release_review_context", root / "scripts" / "release_review_context.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
print(json.dumps(module.extract_context_ranges(sys.argv[2], sys.argv[3], [(int(sys.argv[4]), int(sys.argv[5]))], False)))
"#;
    python_helper(
        script,
        &[path, content, &start.to_string(), &end.to_string()],
    )
}

fn release_review_extract_full_scan_context_ranges(path: &str, content: &str) -> Value {
    let script = r#"
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
spec = importlib.util.spec_from_file_location(
    "release_review_context", root / "scripts" / "release_review_context.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
print(json.dumps(module.extract_context_ranges(sys.argv[2], sys.argv[3], [(1, 1)], True)))
"#;
    python_helper(script, &[path, content])
}

fn release_review_changed_line_ranges(diff: &str) -> Value {
    let script = r#"
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
spec = importlib.util.spec_from_file_location(
    "release_review_context", root / "scripts" / "release_review_context.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
print(json.dumps(module.parse_changed_line_ranges(sys.argv[2])))
"#;
    python_helper(script, &[diff])
}

fn release_review_passes_for(files: &[&str]) -> Value {
    let script = r#"
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
spec = importlib.util.spec_from_file_location(
    "release_review_planning", root / "scripts" / "release_review_planning.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
print(json.dumps(module.build_review_passes(sys.argv[2:])))
"#;
    python_helper(script, files)
}

fn release_review_merge_responses(responses_json: &str) -> Value {
    let script = r#"
import importlib.util
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
spec = importlib.util.spec_from_file_location(
    "review_rust_release_style", root / "scripts" / "review-rust-release-style.py"
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
responses = json.loads(sys.argv[2])
print(json.dumps(module.merge_pass_responses(None, True, responses, [])))
"#;
    python_helper(script, &[responses_json])
}

fn release_review_chunk_helper(context_chars: usize) -> Value {
    let script = r#"
import importlib.util
import json
import pathlib
import sys
import tomllib

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
context_chars = int(sys.argv[2])
version = tomllib.loads((root / "src" / "cli" / "Cargo.toml").read_text())["package"]["version"]

planning_spec = importlib.util.spec_from_file_location(
    "release_review_planning", root / "scripts" / "release_review_planning.py"
)
planning = importlib.util.module_from_spec(planning_spec)
planning_spec.loader.exec_module(planning)

context_spec = importlib.util.spec_from_file_location(
    "release_review_context", root / "scripts" / "release_review_context.py"
)
context = importlib.util.module_from_spec(context_spec)
context_spec.loader.exec_module(context)

review_pass = {"name": "test", "focus": ["budgeting"], "files": ["src/cli/src/main.rs"]}
contexts = [
    {
        "path": "src/cli/src/main.rs",
        "start_line": 1,
        "end_line": 1,
        "content": "x" * context_chars,
    },
    {
        "path": "src/cli/src/main.rs",
        "start_line": 2,
        "end_line": 2,
        "content": "y" * context_chars,
    },
]
chunks, runner_warnings = planning.build_pass_chunks(
    root, str(version), "jj", None, "@", True, review_pass, contexts
)
print(json.dumps({
    "max_input_chars": context.MAX_INPUT_CHARS,
    "chunks": chunks,
    "runner_warnings": runner_warnings,
}))
"#;
    python_helper(script, &[&context_chars.to_string()])
}

fn release_review_test_pass_chunk_helper() -> Value {
    let script = r##"
import importlib.util
import json
import pathlib
import sys
import tomllib

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
version = tomllib.loads((root / "src" / "cli" / "Cargo.toml").read_text())["package"]["version"]

planning_spec = importlib.util.spec_from_file_location(
    "release_review_planning", root / "scripts" / "release_review_planning.py"
)
planning = importlib.util.module_from_spec(planning_spec)
planning_spec.loader.exec_module(planning)

review_pass = {
    "name": "integration_tests",
    "focus": ["test quality"],
    "files": ["src/cli/tests/a.rs", "src/cli/tests/b.rs"],
}
contexts = [
    {
        "path": "src/cli/tests/b.rs",
        "start_line": 1,
        "end_line": 2,
        "content": "#[test]\\nfn sample() {}\\n",
    }
]
chunks, runner_warnings = planning.build_pass_chunks(
    root, str(version), "jj", None, "@", True, review_pass, contexts
)
print(json.dumps({"chunks": chunks, "runner_warnings": runner_warnings}))
"##;
    python_helper(script, &[])
}

fn release_review_partial_skip_chunk_helper() -> Value {
    let script = r#"
import importlib.util
import json
import pathlib
import sys
import tomllib

root = pathlib.Path(sys.argv[1])
sys.path.insert(0, str(root / "scripts"))
version = tomllib.loads((root / "src" / "cli" / "Cargo.toml").read_text())["package"]["version"]

planning_spec = importlib.util.spec_from_file_location(
    "release_review_planning", root / "scripts" / "release_review_planning.py"
)
planning = importlib.util.module_from_spec(planning_spec)
planning_spec.loader.exec_module(planning)

review_pass = {"name": "runtime_and_cli", "focus": ["budgeting"], "files": ["src/cli/src/main.rs"]}
contexts = [
    {
        "path": "src/cli/src/main.rs",
        "start_line": 1,
        "end_line": 20,
        "content": "small\\n",
    },
    {
        "path": "src/cli/src/main.rs",
        "start_line": 200,
        "end_line": 400,
        "content": "x" * 140000,
    },
]
chunks, runner_warnings = planning.build_pass_chunks(
    root, str(version), "jj", None, "@", True, review_pass, contexts
)
print(json.dumps({"chunks": chunks, "runner_warnings": runner_warnings}))
"#;
    python_helper(script, &[])
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.SPEC_OWNED
#[test]
fn release_review_contract_dry_run_passes() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &[]);
    assert!(payload["schema_path"]
        .as_str()
        .unwrap_or_default()
        .ends_with("rust-release-review.schema.json"));
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.DEFAULT_MODEL
#[test]
fn release_review_defaults_to_regular_53_model() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &[]);
    assert_eq!(payload["model"], "gpt-5.3-codex");
    assert_eq!(payload["review_mode"], "default");
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.FAST_MODEL
#[test]
fn release_review_uses_fast_model_when_requested() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &["--fast"]);
    assert_eq!(payload["model"], "gpt-5.3-codex-spark");
    assert_eq!(payload["review_mode"], "fast");
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.SMART_MODEL
#[test]
fn release_review_uses_smart_model_when_requested() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &["--smart"]);
    assert_eq!(payload["model"], "gpt-5.4");
    assert_eq!(payload["review_mode"], "smart");
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.STRUCTURED_OUTPUT
#[test]
fn release_review_validator_accepts_valid_payload_shape() {
    let validated = validate_response_shape_ok(
        r#"{
          "baseline": null,
          "full_scan": true,
          "summary": "clean",
          "warnings": []
        }"#,
    );
    assert_eq!(validated["summary"], "clean");
    let schema = release_review_schema();
    assert_eq!(schema["type"], "object");
    assert!(schema["properties"]["warnings"].is_object());
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.STRUCTURED_OUTPUT
#[test]
fn release_review_validator_rejects_schema_drift() {
    let stderr = validate_response_shape_err(
        r#"{
          "baseline": null,
          "full_scan": true,
          "summary": "clean",
          "warnings": [],
          "unexpected": true
        }"#,
    );
    assert!(stderr.contains("unexpected keys"), "stderr:\n{}", stderr);
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.STRUCTURED_OUTPUT
#[test]
fn release_review_validator_rejects_missing_required_fields() {
    let stderr = validate_response_shape_err(
        r#"{
          "baseline": null,
          "full_scan": true,
          "summary": "clean"
        }"#,
    );
    assert!(
        stderr.contains("missing required keys"),
        "stderr:\n{}",
        stderr
    );
}

#[test]
fn release_review_validator_rejects_empty_warning_evidence() {
    let stderr = validate_response_shape_err(
        r#"{
          "baseline": null,
          "full_scan": true,
          "summary": "warn",
          "warnings": [
            {
              "id": "warn-1",
              "category": "test-quality",
              "severity": "warn",
              "title": "Example warning",
              "why_it_matters": "Warnings should stay actionable.",
              "evidence": [],
              "recommendation": "Include anchored evidence."
            }
          ]
        }"#,
    );
    assert!(stderr.contains("must not be empty"), "stderr:\n{}", stderr);
}

#[test]
fn release_review_validator_rejects_non_string_warning_category_cleanly() {
    let stderr = validate_response_shape_err(
        r#"{
          "baseline": null,
          "full_scan": true,
          "summary": "warn",
          "warnings": [
            {
              "id": "warn-1",
              "category": {"bad": true},
              "severity": "warn",
              "title": "Example warning",
              "why_it_matters": "Warnings should stay actionable.",
              "evidence": [{"path":"src/lib.rs","line":1,"detail":"anchor"}],
              "recommendation": "Use a valid category."
            }
          ]
        }"#,
    );
    assert!(
        stderr.contains("warning `category` must be a string"),
        "stderr:\n{}",
        stderr
    );
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.READ_ONLY_SANDBOX
#[test]
fn release_review_script_uses_read_only_sandbox() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &[]);
    assert_eq!(payload["codex_invocation"]["sandbox_mode"], "read-only");
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.NO_WEB
#[test]
fn release_review_script_disables_web_search() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &[]);
    assert_eq!(payload["codex_invocation"]["web_search"], "disabled");
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.PROJECT_ROOT_READ_SCOPE
#[test]
fn release_review_script_uses_explicit_project_root_read_scope() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &[]);
    assert_eq!(
        payload["codex_invocation"]["filesystem_permissions"][":project_roots"]["."],
        "read"
    );
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.CODE_ONLY_SURFACE
#[test]
fn release_review_full_scan_stays_on_code_surface() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &[]);
    let changed_files = payload["changed_files"]
        .as_array()
        .expect("changed_files should be an array");
    assert!(
        !changed_files.is_empty(),
        "expected at least one review file"
    );
    for path in changed_files {
        let path = path.as_str().unwrap_or_default();
        assert!(
            path.starts_with("src/cli/src/")
                || path.starts_with("src/cli/tests/")
                || path.starts_with("scripts/")
                || path == "src/cli/Cargo.toml",
            "unexpected review path: {path}"
        );
        assert!(
            !path.starts_with("specs/"),
            "specs should not be in review scope"
        );
        assert!(
            !path.starts_with("_project/"),
            "project docs should not be in review scope"
        );
        assert_ne!(path, "README.md", "README should not be in review scope");
    }
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.DIFF_SCOPED_BY_DEFAULT
#[test]
fn release_review_defaults_to_diff_scope_when_base_is_selected() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &["--base", "HEAD~1", "--head", "HEAD"]);
    assert_eq!(payload["baseline"], "HEAD~1");
    assert_eq!(payload["full_scan"], false);
    let all_prompts_include_diff = payload["review_passes"]
        .as_array()
        .expect("review_passes should be an array")
        .iter()
        .flat_map(|pass| {
            pass["chunks"]
                .as_array()
                .expect("chunks should be an array")
                .iter()
        })
        .all(|chunk| {
            chunk["prompt"]
                .as_str()
                .expect("prompt should be present")
                .contains("<diff>")
        });
    assert!(all_prompts_include_diff);
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.REACHABLE_SEMVER_BASELINE
#[test]
fn release_review_defaults_to_latest_reachable_semver_tag() {
    let root = sample_review_repo_with_semver_tag();
    let payload = release_review_dry_run_in(&root, &[]);
    assert_eq!(payload["backend"], "git");
    assert_eq!(payload["baseline"], "v0.0.1");
    assert_eq!(payload["full_scan"], false);
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.FULL_SCAN_FALLBACK_WITHOUT_BASELINE
#[test]
fn release_review_falls_back_to_full_scan_without_semver_baseline() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &[]);
    assert_eq!(payload["baseline"], Value::Null);
    assert_eq!(payload["full_scan"], true);
    let warnings = payload["runner_warnings"]
        .as_array()
        .expect("runner warnings should be an array");
    assert!(
        warnings.iter().any(|item| item
            .as_str()
            .unwrap_or_default()
            .contains("no reachable semver tag found")),
        "runner warnings:\n{}",
        serde_json::to_string_pretty(&payload["runner_warnings"]).unwrap_or_default()
    );
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.SYNTAX_AWARE_CHANGED_CONTEXT
#[test]
fn release_review_extracts_local_rust_item_context() {
    let content = r#"
fn alpha() {
    println!("a");
}

fn beta() {
    println!("b");
}
"#;
    let ranges = release_review_extract_context_ranges("src/cli/src/example.rs", content, 6, 6);
    assert_eq!(ranges, serde_json::json!([[6, 8]]));
}

#[test]
fn release_review_ignores_string_and_comment_braces_when_extracting_rust_context() {
    let content = r#"fn changed_target() {
    let template = "{ not structural }";
    // comment with }
}

fn trailing() {
    println!("trailing");
}
"#;
    let ranges = release_review_extract_context_ranges("src/cli/src/example.rs", content, 2, 2);
    assert_eq!(ranges, serde_json::json!([[1, 4]]));
}

#[test]
fn release_review_full_scan_covers_unmatched_rust_preamble() {
    let content = r#"use crate::demo::Demo;

fn changed_target() {
    println!("hi");
}
"#;
    let ranges = release_review_extract_full_scan_context_ranges("src/cli/src/example.rs", content);
    assert_eq!(ranges, serde_json::json!([[1, 5]]));
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.FULL_SCAN_RUST_ITEM_CONTEXT
#[test]
fn release_review_full_scan_uses_top_level_rust_item_ranges() {
    let content = r#"fn alpha() {
    println!("a");
}

fn beta() {
    println!("b");
}
"#;
    let ranges = release_review_extract_full_scan_context_ranges("src/cli/src/example.rs", content);
    assert_eq!(ranges, serde_json::json!([[1, 3], [5, 7]]));
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.IMPLEMENTATION_QUALITY_PROMPT_SCOPE
#[test]
fn release_review_prompt_stays_on_implementation_quality() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &["--base", "HEAD~1", "--head", "HEAD"]);
    let first_prompt = payload["review_passes"]
        .as_array()
        .expect("review_passes should be an array")
        .iter()
        .flat_map(|pass| {
            pass["chunks"]
                .as_array()
                .expect("chunks should be an array")
                .iter()
        })
        .map(|chunk| chunk["prompt"].as_str().expect("prompt should be present"))
        .next()
        .expect("at least one prompt should be present");

    assert!(first_prompt.contains("implementation-quality review"));
    assert!(first_prompt.contains("Do not perform a spec review or an architecture review."));
    assert!(first_prompt
        .contains("Assume intended product behavior and intended architecture are correct inputs"));
    assert!(first_prompt.contains("Do not recommend different product semantics"));
    assert!(first_prompt.contains("Prefer findings that are likely to matter after refactors"));
    assert!(first_prompt.contains(
        "When the context only includes local snippets, do not speculate about unseen repository areas"
    ));
    assert!(first_prompt.contains(
        "Prefer tests that prove observable outcomes, exact contract shape, and user-visible behavior"
    ));
    assert!(first_prompt.contains("Do not report formatting trivia"));
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.PASS_SELECTION
#[test]
fn release_review_classifies_changed_files_into_stable_passes() {
    let passes = release_review_passes_for(&[
        "src/cli/src/main.rs",
        "src/cli/tests/sample.rs",
        "scripts/review-rust-release-style.py",
        "misc/unmatched.txt",
    ]);
    let passes = passes.as_array().expect("passes should be an array");

    assert!(passes.iter().any(|pass| pass["name"] == "runtime_and_cli"));
    assert!(passes
        .iter()
        .any(|pass| pass["name"] == "integration_tests"));
    assert!(passes.iter().any(|pass| pass["name"] == "quality_tooling"));
    assert!(passes.iter().any(|pass| {
        pass["name"] == "default"
            && pass["files"]
                .as_array()
                .expect("files should be an array")
                .iter()
                .any(|value| value.as_str() == Some("misc/unmatched.txt"))
    }));
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.INPUT_BUDGET
#[test]
fn release_review_chunks_stay_within_budget() {
    let root = sample_review_repo_with_semver_tag();
    let payload = release_review_dry_run_in(&root, &[]);
    for pass in payload["review_passes"]
        .as_array()
        .expect("review_passes should be an array")
    {
        for chunk in pass["chunks"]
            .as_array()
            .expect("chunks should be an array")
        {
            let estimated = chunk["estimated_chars"]
                .as_u64()
                .expect("estimated chars should be numeric");
            let prompt = chunk["prompt"].as_str().expect("prompt should be present");
            assert!(
                estimated <= 128_000,
                "chunk exceeded estimated input budget: {estimated}"
            );
            assert!(
                prompt.len() <= 128_000,
                "chunk exceeded actual input budget: {}",
                prompt.len()
            );
        }
    }
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.CHUNKED_CONTEXT
#[test]
fn release_review_splits_oversized_context_into_multiple_chunks() {
    let payload = release_review_chunk_helper(80_000);
    let chunks = payload["chunks"]
        .as_array()
        .expect("chunks should be an array");
    assert!(
        chunks.len() > 1,
        "expected multiple chunks, got {}",
        chunks.len()
    );
    assert!(payload["runner_warnings"]
        .as_array()
        .expect("runner_warnings should be an array")
        .is_empty());
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.SKIPPED_CHUNK_WARNINGS
#[test]
fn release_review_reports_runner_warning_for_unsendable_chunk() {
    let payload = release_review_chunk_helper(140_000);
    assert!(payload["runner_warnings"]
        .as_array()
        .expect("runner_warnings should be an array")
        .iter()
        .any(|warning| warning
            .as_str()
            .unwrap_or_default()
            .contains("exceeds 128000 char budget")));
    assert!(
        payload["chunks"]
            .as_array()
            .expect("chunks should be an array")
            .iter()
            .any(|chunk| {
                chunk["files"]
                    .as_array()
                    .expect("files should be an array")
                    .iter()
                    .any(|value| value.as_str() == Some("src/cli/src/main.rs"))
                    && chunk["file_contexts"]
                        .as_array()
                        .expect("file_contexts should be an array")
                        .is_empty()
            }),
        "oversized file snippets should still fall back to a diff-only review chunk"
    );
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.DIFF_FALLBACK_FOR_UNCOVERED_CONTEXT
#[test]
fn release_review_keeps_diff_fallback_when_one_context_slice_is_dropped() {
    let payload = release_review_partial_skip_chunk_helper();
    assert!(payload["runner_warnings"]
        .as_array()
        .expect("runner_warnings should be an array")
        .iter()
        .any(|warning| warning
            .as_str()
            .unwrap_or_default()
            .contains("src/cli/src/main.rs:200-400")));
    assert!(
        payload["chunks"]
            .as_array()
            .expect("chunks should be an array")
            .iter()
            .any(|chunk| {
                chunk["files"]
                    .as_array()
                    .expect("files should be an array")
                    .iter()
                    .any(|value| value.as_str() == Some("src/cli/src/main.rs"))
                    && chunk["file_contexts"]
                        .as_array()
                        .expect("file_contexts should be an array")
                        .is_empty()
            }),
        "a partially skipped file should still receive a diff-only fallback chunk"
    );
}

#[test]
fn release_review_avoids_redundant_diff_only_test_chunks_when_context_exists() {
    let payload = release_review_test_pass_chunk_helper();
    let chunks = payload["chunks"]
        .as_array()
        .expect("chunks should be an array");
    assert_eq!(chunks.len(), 1, "expected only the contextual test chunk");
    let files = chunks[0]["files"]
        .as_array()
        .expect("files should be an array");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].as_str(), Some("src/cli/tests/b.rs"));
    assert!(payload["runner_warnings"]
        .as_array()
        .expect("runner_warnings should be an array")
        .is_empty());
}

#[test]
fn release_review_tracks_actual_changed_lines_not_hunk_header_ranges() {
    let diff = r#"diff --git a/src/example.rs b/src/example.rs
index 1111111..2222222 100644
--- a/src/example.rs
+++ b/src/example.rs
@@ -10,3 +10,4 @@ fn demo() {
     let keep = 1;
-    removed();
+    added();
+    also_added();
     trailing();
 }
"#;
    let ranges = release_review_changed_line_ranges(diff);
    assert_eq!(ranges, serde_json::json!({"src/example.rs": [[11, 12]]}));
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.FULL_SCAN_MODE
#[test]
fn release_review_supports_full_scan_mode() {
    let root = sample_review_repo();
    let payload = release_review_dry_run_in(&root, &["--full"]);
    assert_eq!(payload["full_scan"], true);
    assert_eq!(payload["baseline"], Value::Null);
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.WARN_ONLY
#[test]
fn release_review_exits_successfully_when_codex_returns_warnings() {
    let root = sample_review_repo();
    let output = Command::new("python3")
        .arg("scripts/review-rust-release-style.py")
        .arg("--full")
        .arg("--allow-mock")
        .current_dir(&root)
        .env("KIMURA_RUST_RELEASE_REVIEW_ALLOW_MOCK", "1")
        .env(
            "KIMURA_RUST_RELEASE_REVIEW_MOCK_OUTPUT",
            r#"{
              "baseline": null,
              "full_scan": true,
              "summary": "warn",
              "warnings": [
                {
                  "id": "warn-1",
                  "category": "maintainability",
                  "severity": "warn",
                  "title": "Example warning",
                  "why_it_matters": "Warn-only output should not fail the wrapper.",
                  "evidence": [{"path":"src/cli/src/main.rs","line":1,"detail":"example"}],
                  "recommendation": "Review before release."
                }
              ]
            }"#,
        )
        .output()
        .expect("release review script should run with mocked output");

    assert!(
        output.status.success(),
        "stdout:\n{}\n\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let payload: Value =
        serde_json::from_slice(&output.stdout).expect("release review output should be valid json");
    assert_eq!(
        payload["warnings"].as_array().map(|items| items.len()),
        Some(1)
    );
    assert!(
        payload.get("runner_warnings").is_none(),
        "runner warnings should stay local wrapper metadata"
    );
}

#[test]
fn release_review_rejects_mock_env_without_explicit_test_flag() {
    let root = sample_review_repo();
    let output = Command::new("python3")
        .arg("scripts/review-rust-release-style.py")
        .arg("--full")
        .current_dir(&root)
        .env("KIMURA_RUST_RELEASE_REVIEW_ALLOW_MOCK", "1")
        .env(
            "KIMURA_RUST_RELEASE_REVIEW_MOCK_OUTPUT",
            r#"{"baseline":null,"full_scan":true,"summary":"clean","warnings":[]}"#,
        )
        .output()
        .expect("release review script should run");

    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("mock controls are test-only"),
        "stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.STABLE_WARNING_IDS
#[test]
fn release_review_merges_warning_ids_stably() {
    let first = release_review_merge_responses(
        r#"[
          [
            "quality_tooling",
            2,
            {
              "warnings": [
                {
                  "id": "warn-a",
                  "category": "maintainability",
                  "severity": "warn",
                  "title": "Chunked warning",
                  "why_it_matters": "Ordering should not change identity.",
                  "evidence": [
                    {"path":"scripts/review-rust-release-style.py","line":100,"detail":"First anchor"}
                  ],
                  "recommendation": "Keep ids stable."
                }
              ]
            }
          ],
          [
            "runtime_and_cli",
            1,
            {
              "warnings": [
                {
                  "id": "warn-b",
                  "category": "maintainability",
                  "severity": "warn",
                  "title": "Runtime warning",
                  "why_it_matters": "Sorting should use stable anchors.",
                  "evidence": [
                    {"path":"src/cli/src/main.rs","line":10,"detail":"Runtime anchor"}
                  ],
                  "recommendation": "Keep output deterministic."
                }
              ]
            }
          ]
        ]"#,
    );
    let second = release_review_merge_responses(
        r#"[
          [
            "runtime_and_cli",
            1,
            {
              "warnings": [
                {
                  "id": "warn-b",
                  "category": "maintainability",
                  "severity": "warn",
                  "title": "Runtime warning",
                  "why_it_matters": "Sorting should use stable anchors.",
                  "evidence": [
                    {"path":"src/cli/src/main.rs","line":10,"detail":"Runtime anchor"}
                  ],
                  "recommendation": "Keep output deterministic."
                }
              ]
            }
          ],
          [
            "quality_tooling",
            2,
            {
              "warnings": [
                {
                  "id": "warn-a",
                  "category": "maintainability",
                  "severity": "warn",
                  "title": "Chunked warning",
                  "why_it_matters": "Ordering should not change identity.",
                  "evidence": [
                    {"path":"scripts/review-rust-release-style.py","line":100,"detail":"First anchor"}
                  ],
                  "recommendation": "Keep ids stable."
                }
              ]
            }
          ]
        ]"#,
    );

    assert_eq!(first["warnings"], second["warnings"]);
    let ids = first["warnings"]
        .as_array()
        .expect("warnings should be an array")
        .iter()
        .map(|warning| warning["id"].as_str().unwrap_or_default().to_string())
        .collect::<Vec<_>>();
    assert!(ids
        .iter()
        .any(|id| id.starts_with("quality_tooling:maintainability:")));
    assert!(ids
        .iter()
        .any(|id| id.starts_with("runtime_and_cli:maintainability:")));
    assert!(ids.iter().all(|id| !id.contains("chunk2")));
}

#[test]
fn release_review_merge_output_is_stable_across_response_order() {
    let first = release_review_merge_responses(
        r#"[
          [
            "quality_tooling",
            2,
            {
              "warnings": [
                {
                  "id": "warn-a",
                  "category": "maintainability",
                  "severity": "warn",
                  "title": "Chunked warning",
                  "why_it_matters": "Ordering should not change identity.",
                  "evidence": [
                    {"path":"scripts/review-rust-release-style.py","line":100,"detail":"First anchor"}
                  ],
                  "recommendation": "Keep ids stable."
                }
              ]
            }
          ],
          [
            "runtime_and_cli",
            1,
            {
              "warnings": [
                {
                  "id": "warn-b",
                  "category": "maintainability",
                  "severity": "warn",
                  "title": "Runtime warning",
                  "why_it_matters": "Sorting should use stable anchors.",
                  "evidence": [
                    {"path":"src/cli/src/main.rs","line":10,"detail":"Runtime anchor"}
                  ],
                  "recommendation": "Keep output deterministic."
                }
              ]
            }
          ]
        ]"#,
    );
    let second = release_review_merge_responses(
        r#"[
          [
            "runtime_and_cli",
            1,
            {
              "warnings": [
                {
                  "id": "warn-b",
                  "category": "maintainability",
                  "severity": "warn",
                  "title": "Runtime warning",
                  "why_it_matters": "Sorting should use stable anchors.",
                  "evidence": [
                    {"path":"src/cli/src/main.rs","line":10,"detail":"Runtime anchor"}
                  ],
                  "recommendation": "Keep output deterministic."
                }
              ]
            }
          ],
          [
            "quality_tooling",
            2,
            {
              "warnings": [
                {
                  "id": "warn-a",
                  "category": "maintainability",
                  "severity": "warn",
                  "title": "Chunked warning",
                  "why_it_matters": "Ordering should not change identity.",
                  "evidence": [
                    {"path":"scripts/review-rust-release-style.py","line":100,"detail":"First anchor"}
                  ],
                  "recommendation": "Keep ids stable."
                }
              ]
            }
          ]
        ]"#,
    );
    assert_eq!(first["warnings"], second["warnings"]);
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.LOCAL_ONLY
#[test]
fn release_review_refuses_live_codex_invocation_in_ci() {
    let root = sample_review_repo();
    let output = Command::new("python3")
        .arg("scripts/review-rust-release-style.py")
        .arg("--full")
        .current_dir(&root)
        .env("CI", "1")
        .output()
        .expect("release review script should run");

    assert!(
        !output.status.success(),
        "release review unexpectedly succeeded in CI"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("rust release review is local-only and must not invoke Codex from CI"),
        "stderr:\n{}",
        stderr
    );
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.NO_BYTECODE_ARTIFACTS
#[test]
fn release_review_does_not_leave_python_bytecode_artifacts() {
    let root = sample_review_repo();
    let pycache = root.join("scripts").join("__pycache__");
    if pycache.exists() {
        fs::remove_dir_all(&pycache).expect("stale __pycache__ should be removable");
    }

    let _payload = release_review_dry_run_in(&root, &["--full"]);
    assert!(
        !pycache.exists(),
        "__pycache__ should not be created by release review"
    );
}

// @verifies QUALITY.RUST.RELEASE_REVIEW.MANUAL_ONLY
#[test]
fn release_review_is_not_wired_into_ci_workflows_or_release_publication() {
    let script = release_review_script();
    for workflow in workflow_files() {
        let body = fs::read_to_string(&workflow).expect("workflow file should be readable");
        assert!(
            !body.contains("review-rust-release-style.py"),
            "workflow {} should not invoke the local release review directly",
            workflow.display()
        );
    }
    assert!(script.contains("if __name__ == \"__main__\":"));
}
