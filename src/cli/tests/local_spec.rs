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

fn run_cli_in(cwd: &Path, args: &[&str]) -> Output {
    Command::new(binary_path())
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("failed to run tjj {:?} in {}: {err}", args, cwd.display()))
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

fn run_ok_in(cwd: &Path, args: &[&str]) -> String {
    let output = run_cli_in(cwd, args);
    if !output.status.success() {
        panic!(
            "command failed: tjj {:?} in {}\n{}",
            args,
            cwd.display(),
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

fn write_task_file(repo_root: &Path, task_id: &str, task: &Value) {
    let path = repo_root.join(".tjj").join("tasks").join(format!("{task_id}.toml"));
    fs::write(&path, task.to_string())
        .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", path.display()));
}

fn ensure_table<'a>(value: &'a mut Value, key: &str) -> &'a mut toml::map::Map<String, Value> {
    if !matches!(value.get(key), Some(Value::Table(_))) {
        value[key] = Value::Table(Default::default());
    }
    value[key]
        .as_table_mut()
        .expect("value should be a table after initialization")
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

fn task_status(repo_root: &Path, task_id: &str) -> String {
    task_file(repo_root, task_id)["status"]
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
    let output = run_ok(&repo_root, &["do", "--try", "1"]);
    assert!(output.contains("Local retrieval packet"));
    assert!(output.contains("Local intent: alpha path"));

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
    assert!(output.contains("Local retrieval packet"));
    assert!(output.contains("Local intent: linear path"));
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

#[test]
fn do_emits_retrieval_packet_with_task_context_and_intent() {
    let repo_root = unique_temp_dir("retrieval-packet");
    init_started_task(&repo_root, "1");

    let mut task = task_file(&repo_root, "1");
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "description".to_string(),
        Value::String("Task-level description".to_string()),
    );
    root.insert(
        "planned_work".to_string(),
        Value::Array(vec![
        Value::String("touch parser".to_string()),
        Value::String("update tests".to_string()),
        ]),
    );
    let context = ensure_table(&mut task, "context");
    context.insert(
        "refs".to_string(),
        Value::Array(vec![
        Value::String("README.md".to_string()),
        Value::String("docs/change-model.md".to_string()),
        ]),
    );
    context.insert(
        "guidance".to_string(),
        Value::Array(vec![
        Value::String("Prefer thin jj wrappers".to_string()),
        Value::String("Keep output machine-readable".to_string()),
        ]),
    );
    write_task_file(&repo_root, "1", &task);

    let output = run_ok(&repo_root, &["do", "refine", "retrieval", "contract"]);
    assert!(output.contains("Local retrieval packet"));
    assert!(output.contains("Task: 1 spec task"));
    assert!(output.contains("Local intent: refine retrieval contract"));
    assert!(output.contains("Task description:"));
    assert!(output.contains("- Task-level description"));
    assert!(output.contains("Planned work:"));
    assert!(output.contains("- touch parser"));
    assert!(output.contains("- update tests"));
    assert!(output.contains("Context refs:"));
    assert!(output.contains("- README.md"));
    assert!(output.contains("- docs/change-model.md"));
    assert!(output.contains("Context guidance:"));
    assert!(output.contains("- Prefer thin jj wrappers"));
    assert!(output.contains("- Keep output machine-readable"));
}

#[test]
fn workspace_binding_uses_real_current_jj_workspace() {
    let repo_root = unique_temp_dir("workspace-binding");
    init_started_task(&repo_root, "1");

    let sibling = repo_root.join("sibling");
    let add_output = Command::new("jj")
        .current_dir(&repo_root)
        .args(["workspace", "add", "sibling"])
        .output()
        .expect("failed to add jj workspace");
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );

    let create_output = run_ok_in(&sibling, &["task", "create", "workspace", "two", "--no-parent"]);
    assert!(create_output.contains("Created task 2: workspace two"));

    let start_output = run_ok_in(&sibling, &["task", "start", "2"]);
    assert!(start_output.contains("Started task 2 in workspace sibling"));
    assert!(start_output.contains("Workspace: sibling"));

    let sibling_status = run_ok_in(&sibling, &["task", "status"]);
    assert!(sibling_status.contains("Workspace: sibling"));
    assert!(sibling_status.contains("Active task: 2"));

    let default_status = run_ok(&repo_root, &["task", "status"]);
    assert!(default_status.contains("Workspace: default"));
    assert!(default_status.contains("Active task: 1"));

    let task_two = task_file(&repo_root, "2");
    assert_eq!(
        task_two["jj"]["workspace"].as_str().unwrap_or_default(),
        "sibling"
    );
}

#[test]
fn done_records_durable_checkpoint_and_keeps_task_open() {
    let repo_root = unique_temp_dir("done-checkpoint");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["do", "checkpoint", "contract"]);
    write_file(&repo_root, "checkpoint.txt", "checkpointed\n");

    let done_output = run_ok(&repo_root, &["done"]);
    assert!(done_output.contains("Closed active do"));
    assert!(done_output.contains("Recorded do checkpoint"));
    assert!(done_output.contains("Description: checkpoint contract"));

    let task = task_file(&repo_root, "1");
    let history = task["do_history"]
        .as_array()
        .expect("do_history should be an array");
    assert_eq!(history.len(), 1);
    let checkpoint = history[0]
        .as_table()
        .expect("checkpoint entry should be a table");
    assert_eq!(
        checkpoint["description"].as_str().unwrap_or_default(),
        "checkpoint contract"
    );
    assert_eq!(
        checkpoint["workspace"].as_str().unwrap_or_default(),
        "default"
    );
    assert_eq!(
        checkpoint["change_id"].as_str().unwrap_or_default(),
        task_change_id(&repo_root, "1")
    );
    assert!(!checkpoint["recorded_at"].as_str().unwrap_or_default().is_empty());

    assert_ne!(task_status(&repo_root, "1"), "closed");

    let task_show = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(task_show.contains("Do checkpoints: 1"));
    assert!(task_show.contains("Latest do checkpoint:"));
    assert!(task_show.contains("- description: checkpoint contract"));
}
