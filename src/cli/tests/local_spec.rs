use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use toml::Value;

static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn binary_path() -> PathBuf {
    std::env::var_os("CARGO_BIN_EXE_tjj-cli")
        .or_else(|| std::env::var_os("CARGO_BIN_EXE_tjj_cli"))
        .map(PathBuf::from)
        .expect("cargo test should provide the built CLI binary path")
}

fn unique_temp_dir(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos();
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    path.push(format!("tjj-{name}-{nanos}-{counter}"));
    fs::create_dir_all(&path).expect("failed to create temp test directory");
    path
}

fn combined_output(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    format!("{stdout}{stderr}")
}

fn run_cli(repo_root: &Path, args: &[&str]) -> Output {
    Command::new(binary_path())
        .current_dir(repo_root)
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("failed to run tjj {:?}: {err}", args))
}

fn run_ok(repo_root: &Path, args: &[&str]) -> String {
    let output = run_cli(repo_root, args);
    if !output.status.success() {
        panic!(
            "command failed: tjj {:?}\n{}",
            args,
            combined_output(&output)
        );
    }
    combined_output(&output)
}

fn write_file(repo_root: &Path, path: &str, contents: &str) {
    fs::write(repo_root.join(path), contents).expect("failed to write test file");
}

fn read_file(repo_root: &Path, path: &str) -> String {
    fs::read_to_string(repo_root.join(path)).expect("failed to read test file")
}

fn task_file(repo_root: &Path, task_id: &str) -> Value {
    let path = repo_root.join(".tjj").join("tasks").join(format!("{task_id}.toml"));
    let raw = fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!("failed to read task file {}: {err}", path.display())
    });
    raw.parse::<Value>()
        .unwrap_or_else(|err| panic!("failed to parse task file {}: {err}", path.display()))
}

fn archived_try_file(repo_root: &Path, task_id: &str, try_id: &str) -> Value {
    let path = repo_root
        .join(".tjj")
        .join("runtime")
        .join("tries")
        .join(task_id)
        .join(format!("{try_id}.toml"));
    let raw = fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!("failed to read archived try file {}: {err}", path.display())
    });
    raw.parse::<Value>()
        .unwrap_or_else(|err| panic!("failed to parse archived try {}: {err}", path.display()))
}

fn current_jj_change_id(repo_root: &Path) -> String {
    let output = Command::new("jj")
        .current_dir(repo_root)
        .args(["log", "-r", "@", "--no-graph", "-T", "change_id"])
        .output()
        .expect("failed to run jj log");
    assert!(
        output.status.success(),
        "jj log failed: {}",
        combined_output(&output)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn task_change_id(repo_root: &Path, task_id: &str) -> String {
    task_file(repo_root, task_id)["jj"]["change_id"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn init_started_task(repo_root: &Path, task_id: &str) {
    run_ok(repo_root, &["init", "--vcs", "jj"]);
    run_ok(repo_root, &["task", "create", "spec", "task"]);
    run_ok(repo_root, &["task", "start", task_id]);
}

#[test]
fn archived_try_promotion_restores_archived_content_and_updates_task_binding() {
    let repo_root = unique_temp_dir("archived-try");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["try", "alpha", "path"]);
    write_file(&repo_root, "trial.txt", "alpha try\n");

    let second_try = run_ok(&repo_root, &["try", "beta", "path"]);
    assert!(second_try.contains("Archived try: 1"));

    let archived = archived_try_file(&repo_root, "1", "1");
    assert!(!archived["change_id"].as_str().unwrap_or_default().is_empty());
    assert!(!archived["commit_id"].as_str().unwrap_or_default().is_empty());

    write_file(&repo_root, "trial.txt", "beta try\n");
    run_ok(&repo_root, &["do", "--try", "1"]);

    assert_eq!(read_file(&repo_root, "trial.txt"), "alpha try\n");
    assert_eq!(task_change_id(&repo_root, "1"), current_jj_change_id(&repo_root));

    run_ok(&repo_root, &["done"]);
    assert!(
        !repo_root
            .join(".tjj")
            .join("runtime")
            .join("local")
            .join("default.toml")
            .exists()
    );
}

#[test]
fn do_from_active_try_archives_current_try_and_resets_to_origin() {
    let repo_root = unique_temp_dir("do-from-try");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["try", "speculative", "path"]);
    write_file(&repo_root, "trial.txt", "speculative try\n");

    let output = run_ok(&repo_root, &["do", "linear", "path"]);
    assert!(output.contains("Archived try: 1"));
    assert!(output.contains("Active local mode: do"));

    assert!(
        !repo_root.join("trial.txt").exists(),
        "do from try should reset the working copy to the try origin"
    );
    assert_eq!(task_change_id(&repo_root, "1"), current_jj_change_id(&repo_root));
}

#[test]
fn try_ids_are_monotonic_and_scoped_per_task() {
    let repo_root = unique_temp_dir("try-ids");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["try", "one"]);
    write_file(&repo_root, "trial.txt", "one\n");
    run_ok(&repo_root, &["try", "two"]);
    write_file(&repo_root, "trial.txt", "two\n");
    run_ok(&repo_root, &["try", "three"]);

    assert!(repo_root
        .join(".tjj")
        .join("runtime")
        .join("tries")
        .join("1")
        .join("1.toml")
        .exists());
    assert!(repo_root
        .join(".tjj")
        .join("runtime")
        .join("tries")
        .join("1")
        .join("2.toml")
        .exists());

    run_ok(&repo_root, &["do", "--this"]);
    run_ok(&repo_root, &["done"]);

    run_ok(&repo_root, &["task", "create", "second", "task", "--no-parent"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["try", "second-one"]);
    write_file(&repo_root, "second.txt", "task two\n");
    run_ok(&repo_root, &["try", "second-two"]);

    assert!(repo_root
        .join(".tjj")
        .join("runtime")
        .join("tries")
        .join("2")
        .join("1.toml")
        .exists());
}
