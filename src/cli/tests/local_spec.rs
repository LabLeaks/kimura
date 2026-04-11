use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value as JsonValue;
use sha2::{Digest, Sha256};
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

fn run_cli_with_env(repo_root: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new(binary_path());
    command.current_dir(repo_root).args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    command
        .output()
        .unwrap_or_else(|err| panic!("failed to run tjj {:?} with env: {err}", args))
}

fn run_cli_with_owned_env(repo_root: &Path, args: &[&str], envs: &[(String, String)]) -> Output {
    let mut command = Command::new(binary_path());
    command.current_dir(repo_root).args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    command
        .output()
        .unwrap_or_else(|err| panic!("failed to run tjj {:?} with owned env: {err}", args))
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

fn run_ok_with_env(repo_root: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let output = run_cli_with_env(repo_root, args, envs);
    if !output.status.success() {
        panic!(
            "command failed: tjj {:?}\n{}",
            args,
            combined_output(&output)
        );
    }
    output
}

fn run_ok_with_owned_env(repo_root: &Path, args: &[&str], envs: &[(String, String)]) -> Output {
    let output = run_cli_with_owned_env(repo_root, args, envs);
    if !output.status.success() {
        panic!(
            "command failed: tjj {:?}\n{}",
            args,
            combined_output(&output)
        );
    }
    output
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

fn run_err(repo_root: &Path, args: &[&str]) -> String {
    let output = run_cli(repo_root, args);
    if output.status.success() {
        panic!("command unexpectedly succeeded: tjj {:?}", args);
    }
    combined_output(&output)
}

fn run_err_with_owned_env(repo_root: &Path, args: &[&str], envs: &[(String, String)]) -> String {
    let output = run_cli_with_owned_env(repo_root, args, envs);
    if output.status.success() {
        panic!("command unexpectedly succeeded: tjj {:?}", args);
    }
    combined_output(&output)
}

fn write_file(repo_root: &Path, path: &str, contents: &str) {
    fs::write(repo_root.join(path), contents).expect("failed to write test file");
}

fn read_file(repo_root: &Path, path: &str) -> String {
    fs::read_to_string(repo_root.join(path)).expect("failed to read test file")
}

fn try_read_file(repo_root: &Path, path: &str) -> Option<String> {
    fs::read_to_string(repo_root.join(path)).ok()
}

fn run_jj(repo_root: &Path, args: &[&str]) -> Output {
    Command::new("jj")
        .current_dir(repo_root)
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("failed to run jj {:?}: {err}", args))
}

fn run_jj_ok(repo_root: &Path, args: &[&str]) -> String {
    let output = run_jj(repo_root, args);
    if !output.status.success() {
        panic!(
            "command failed: jj {:?}\n{}",
            args,
            combined_output(&output)
        );
    }
    combined_output(&output)
}

fn run_jj_ok_in(cwd: &Path, args: &[&str]) -> String {
    let output = Command::new("jj")
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("failed to run jj {:?} in {}: {err}", args, cwd.display()));
    if !output.status.success() {
        panic!(
            "command failed: jj {:?} in {}\n{}",
            args,
            cwd.display(),
            combined_output(&output)
        );
    }
    combined_output(&output)
}

fn run_git(repo_root: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .current_dir(repo_root)
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("failed to run git {:?}: {err}", args))
}

fn run_git_ok(repo_root: &Path, args: &[&str]) -> String {
    let output = run_git(repo_root, args);
    if !output.status.success() {
        panic!(
            "command failed: git {:?}\n{}",
            args,
            combined_output(&output)
        );
    }
    combined_output(&output)
}

fn task_file(repo_root: &Path, task_id: &str) -> Value {
    let path = repo_root.join(".tjj").join("tasks").join(format!("{task_id}.toml"));
    let raw = fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!("failed to read task file {}: {err}", path.display())
    });
    raw.parse::<Value>()
        .unwrap_or_else(|err| panic!("failed to parse task file {}: {err}", path.display()))
}

fn string_array_at<'a>(value: &'a Value, path: &[&str]) -> Vec<&'a str> {
    let mut current = value;
    for key in path {
        let Some(next) = current.get(*key) else {
            return Vec::new();
        };
        current = next;
    }
    current
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

fn acceptance_contract_items(task: &Value) -> Vec<serde_json::Value> {
    task.get("acceptance")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|item| {
            serde_json::json!({
                "id": item.get("id").and_then(Value::as_str).unwrap_or_default(),
                "item_type": item.get("type").and_then(Value::as_str).unwrap_or_default(),
                "description": item.get("description").and_then(Value::as_str).unwrap_or_default(),
                "command": item.get("command").and_then(Value::as_str).unwrap_or_default(),
                "reviewer_profile": item
                    .get("reviewer_profile")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            })
        })
        .collect()
}

fn recompute_contract_digest(task: &mut Value) {
    let payload = serde_json::json!({
        "id": task.get("id").and_then(Value::as_str).unwrap_or_default(),
        "title": task.get("title").and_then(Value::as_str).unwrap_or_default(),
        "parent_task": task.get("parent_task").and_then(Value::as_str).unwrap_or_default(),
        "depends_on": task
            .get("depends_on")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>(),
        "description": task.get("description").and_then(Value::as_str).unwrap_or_default(),
        "planned_work": task
            .get("planned_work")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>(),
        "context_refs": task
            .get("context")
            .and_then(|value| value.get("refs"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>(),
        "context_guidance": task
            .get("context")
            .and_then(|value| value.get("guidance"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>(),
        "acceptance_contract": acceptance_contract_items(task),
    });
    let digest = hex::encode(Sha256::digest(
        serde_json::to_vec(&payload).expect("failed to serialize task contract payload"),
    ));
    task["contract_digest"] = Value::String(digest);
}

fn write_task_file(repo_root: &Path, task_id: &str, task: &Value) {
    let path = repo_root.join(".tjj").join("tasks").join(format!("{task_id}.toml"));
    let mut task = task.clone();
    recompute_contract_digest(&mut task);
    fs::write(&path, task.to_string())
        .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", path.display()));
}

fn write_template(repo_root: &Path, name: &str, contents: &str) {
    let path = repo_root
        .join(".tjj")
        .join("templates")
        .join(format!("{name}.toml"));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|err| panic!("failed to create template dir {}: {err}", parent.display()));
    }
    fs::write(&path, contents)
        .unwrap_or_else(|err| panic!("failed to write template {}: {err}", path.display()));
}

fn write_workspace_task_id(repo_root: &Path, workspace_name: &str, task_id: &str) {
    let path = repo_root
        .join(".tjj")
        .join("workspaces")
        .join(format!("{workspace_name}.toml"));
    fs::write(&path, format!("task_id = \"{task_id}\"\n")).unwrap_or_else(|err| {
        panic!(
            "failed to write workspace state {}: {err}",
            path.display()
        )
    });
}

fn read_workspace_task_id_from_path(path: &Path) -> String {
    let raw = fs::read_to_string(path).unwrap_or_default();
    raw.parse::<Value>()
        .ok()
        .and_then(|value| {
            value
                .get("task_id")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_default()
}

fn signoff_state_home(repo_root: &Path) -> PathBuf {
    repo_root.join(".tmp").join("xdg-state")
}

fn signoff_env(repo_root: &Path) -> Vec<(String, String)> {
    vec![(
        "XDG_STATE_HOME".to_string(),
        signoff_state_home(repo_root).display().to_string(),
    )]
}

fn write_secret(repo_root: &Path, contents: &str) {
    let path = signoff_state_home(repo_root).join("tjj").join("signoff-secret");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("failed to create audit secret directory");
    }
    fs::write(&path, contents)
        .unwrap_or_else(|err| panic!("failed to write audit secret {}: {err}", path.display()));
}

fn write_executable_script(path: &Path, contents: &str) {
    fs::write(path, contents).unwrap_or_else(|err| {
        panic!("failed to write script {}: {err}", path.display())
    });
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let mut permissions = fs::metadata(path)
            .unwrap_or_else(|err| panic!("failed to stat script {}: {err}", path.display()))
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).unwrap_or_else(|err| {
            panic!(
                "failed to set permissions on script {}: {err}",
                path.display()
            )
        });
    }
}

fn normalized_path_string(path: &Path) -> String {
    fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

fn audit_artifact_path(repo_root: &Path, task_id: &str, acceptance_id: &str) -> PathBuf {
    repo_root
        .join(".tjj")
        .join("reviews")
        .join(task_id)
        .join(format!("{acceptance_id}.json"))
}

fn audit_failure_dir(repo_root: &Path, task_id: &str, acceptance_id: &str) -> PathBuf {
    repo_root
        .join(".tjj")
        .join("reviews")
        .join(task_id)
        .join("failures")
        .join(acceptance_id)
}

fn archived_task_path(repo_root: &Path, task_id: &str) -> PathBuf {
    repo_root
        .join(".tjj")
        .join("tasks")
        .join("archive")
        .join(format!("{task_id}.toml"))
}

fn archived_task_file(repo_root: &Path, task_id: &str) -> Value {
    let path = archived_task_path(repo_root, task_id);
    let raw = fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!("failed to read archived task {}: {err}", path.display())
    });
    raw.parse::<Value>()
        .unwrap_or_else(|err| panic!("failed to parse archived task {}: {err}", path.display()))
}

fn newest_rollup_record_path(repo_root: &Path) -> PathBuf {
    let rollups_dir = repo_root.join(".tjj").join("rollups");
    let mut entries = fs::read_dir(&rollups_dir)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", rollups_dir.display()))
        .flatten()
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    entries.sort();
    entries
        .pop()
        .unwrap_or_else(|| panic!("expected rollup record in {}", rollups_dir.display()))
}

fn rollup_record(repo_root: &Path) -> Value {
    let path = newest_rollup_record_path(repo_root);
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read rollup record {}: {err}", path.display()));
    raw.parse::<Value>()
        .unwrap_or_else(|err| panic!("failed to parse rollup record {}: {err}", path.display()))
}

fn read_audit_artifact(repo_root: &Path, task_id: &str, acceptance_id: &str) -> JsonValue {
    let path = audit_artifact_path(repo_root, task_id, acceptance_id);
    let raw = fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!("failed to read audit artifact {}: {err}", path.display())
    });
    serde_json::from_str(&raw)
        .unwrap_or_else(|err| panic!("failed to parse audit artifact {}: {err}", path.display()))
}

fn write_audit_artifact(repo_root: &Path, task_id: &str, acceptance_id: &str, value: &JsonValue) {
    let path = audit_artifact_path(repo_root, task_id, acceptance_id);
    fs::write(&path, serde_json::to_string_pretty(value).expect("failed to render audit artifact"))
        .unwrap_or_else(|err| panic!("failed to write audit artifact {}: {err}", path.display()));
}

fn ensure_table<'a>(value: &'a mut Value, key: &str) -> &'a mut toml::map::Map<String, Value> {
    if !matches!(value.get(key), Some(Value::Table(_))) {
        value[key] = Value::Table(Default::default());
    }
    value[key]
        .as_table_mut()
        .expect("value should be a table after initialization")
}

fn set_task_acceptance(repo_root: &Path, task_id: &str, acceptance: Vec<Value>) {
    let mut task = task_file(repo_root, task_id);
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert("acceptance".to_string(), Value::Array(acceptance));
    write_task_file(repo_root, task_id, &task);
}

fn set_task_context_refs(repo_root: &Path, task_id: &str, refs: Vec<&str>) {
    let mut task = task_file(repo_root, task_id);
    let context = ensure_table(&mut task, "context");
    context.insert(
        "refs".to_string(),
        Value::Array(
            refs.into_iter()
                .map(|value| Value::String(value.to_string()))
                .collect(),
        ),
    );
    write_task_file(repo_root, task_id, &task);
}

fn set_task_guidance_and_planned_work(
    repo_root: &Path,
    task_id: &str,
    guidance: Vec<&str>,
    planned_work: Vec<&str>,
) {
    let mut task = task_file(repo_root, task_id);
    let context = ensure_table(&mut task, "context");
    context.insert(
        "guidance".to_string(),
        Value::Array(
            guidance
                .into_iter()
                .map(|value| Value::String(value.to_string()))
                .collect(),
        ),
    );
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "planned_work".to_string(),
        Value::Array(
            planned_work
                .into_iter()
                .map(|value| Value::String(value.to_string()))
                .collect(),
        ),
    );
    write_task_file(repo_root, task_id, &task);
}

fn archived_try_entry(repo_root: &Path, task_id: &str, try_id: &str) -> Value {
    task_file(repo_root, task_id)["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array")
        .iter()
        .find(|entry| entry["id"].as_str().unwrap_or_default() == try_id)
        .cloned()
        .unwrap_or_else(|| panic!("missing archived try {task_id}:{try_id}"))
}

fn watch_runtime_state(repo_root: &Path, workspace_name: &str) -> Value {
    let path = repo_root
        .join(".tjj")
        .join("runtime")
        .join("watch")
        .join(format!("{workspace_name}.toml"));
    let raw = fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!("failed to read watch state {}: {err}", path.display())
    });
    raw.parse::<Value>()
        .unwrap_or_else(|err| panic!("failed to parse watch state {}: {err}", path.display()))
}

fn workspace_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    repo_root
        .join(".tjj")
        .join("workspaces")
        .join(format!("{workspace_name}.toml"))
}

fn managed_workspace_root_dir(repo_root: &Path) -> PathBuf {
    let repo_name = repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repo");
    repo_root
        .parent()
        .unwrap_or(repo_root)
        .join(format!(".{repo_name}-tjj-workspaces"))
}

fn managed_workspace_path(repo_root: &Path, task_id: &str) -> PathBuf {
    managed_workspace_root_dir(repo_root).join(format!("task-{task_id}"))
}

fn local_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    repo_root
        .join(".tjj")
        .join("runtime")
        .join("local")
        .join(format!("{workspace_name}.toml"))
}

fn lease_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    repo_root
        .join(".tjj")
        .join("runtime")
        .join("leases")
        .join(format!("{workspace_name}.toml"))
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

fn current_jj_change_id_in(cwd: &Path) -> String {
    let output = Command::new("jj")
        .current_dir(cwd)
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
fn init_requires_explicit_vcs_in_empty_directory() {
    let repo_root = unique_temp_dir("init-empty-needs-vcs");
    let output = run_err(&repo_root, &["init"]);
    assert!(output.contains("could not detect an existing jj or git repo"));
    assert!(output.contains("tjj init --vcs=jj"));
}

#[test]
fn init_bootstraps_new_jj_repo_when_requested() {
    let repo_root = unique_temp_dir("init-new-jj");
    let output = run_ok(&repo_root, &["init", "--vcs", "jj"]);
    assert!(output.contains("Initialized tjj repo:"));
    assert!(output.contains("VCS: created new colocated jj repo"));
    assert!(repo_root.join(".tjj.toml").exists());
    assert!(repo_root.join(".tjj").join("tasks").exists());
    assert!(
        run_jj(&repo_root, &["root"]).status.success(),
        "jj root should succeed after init"
    );
}

#[test]
fn init_reuses_existing_jj_repo() {
    let repo_root = unique_temp_dir("init-existing-jj");
    run_jj_ok(&repo_root, &["git", "init", "."]);

    let output = run_ok(&repo_root, &["init"]);
    assert!(output.contains("VCS: using existing jj repo"));
    assert!(repo_root.join(".tjj.toml").exists());
}

#[test]
fn init_adopts_existing_git_repo_into_colocated_jj() {
    let repo_root = unique_temp_dir("init-adopt-git");
    run_git_ok(&repo_root, &["init", "."]);

    let output = run_ok(&repo_root, &["init"]);
    assert!(output.contains("VCS: adopted existing git repo into colocated jj"));
    assert!(repo_root.join(".tjj.toml").exists());
    assert!(
        run_jj(&repo_root, &["root"]).status.success(),
        "jj root should succeed after git adoption"
    );
}

#[test]
fn task_create_infers_active_parent_and_inherits_parent_context() {
    let repo_root = unique_temp_dir("task-create-infers-parent");
    init_started_task(&repo_root, "1");
    set_task_context_refs(&repo_root, "1", vec!["README.md", "docs/spec.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["parent guidance"],
        vec!["inherit parent context"],
    );

    let output = run_ok(&repo_root, &["task", "create", "child", "task"]);
    assert!(output.contains("Created task 2: child task"));

    let child = task_file(&repo_root, "2");
    assert_eq!(
        child.get("parent_task").and_then(Value::as_str).unwrap_or_default(),
        "1"
    );
    let refs = string_array_at(&child, &["context", "refs"]);
    assert!(refs.contains(&"README.md"));
    assert!(refs.contains(&"docs/spec.md"));
    assert_eq!(
        string_array_at(&child, &["context", "guidance"]),
        vec!["parent guidance"]
    );
}

#[test]
fn task_create_no_parent_forces_root_even_with_active_task() {
    let repo_root = unique_temp_dir("task-create-no-parent");
    init_started_task(&repo_root, "1");
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["parent guidance"],
        vec!["parent work"],
    );

    let output = run_ok(&repo_root, &["task", "create", "--no-parent", "root", "task"]);
    assert!(output.contains("Created task 2: root task"));

    let root_task = task_file(&repo_root, "2");
    assert_eq!(
        root_task
            .get("parent_task")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        ""
    );
    let refs = string_array_at(&root_task, &["context", "refs"]);
    assert!(!refs.contains(&"README.md"));
    let guidance = string_array_at(&root_task, &["context", "guidance"]);
    assert!(!guidance.contains(&"parent guidance"));
}

#[test]
fn task_create_explicit_parent_overrides_active_task_and_inherits_recursively() {
    let repo_root = unique_temp_dir("task-create-explicit-parent");
    init_started_task(&repo_root, "1");
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["parent work"],
        vec!["root guidance"],
    );

    run_ok(&repo_root, &["task", "create", "child"]);
    let mut child = task_file(&repo_root, "2");
    child["context"]["refs"] = Value::Array(vec![
        Value::String("README.md".to_string()),
        Value::String("docs/child.md".to_string()),
    ]);
    child["context"]["guidance"] = Value::Array(vec![
        Value::String("root guidance".to_string()),
        Value::String("child guidance".to_string()),
    ]);
    write_task_file(&repo_root, "2", &child);

    let output = run_ok(
        &repo_root,
        &["task", "create", "--parent", "2", "grandchild"],
    );
    assert!(output.contains("Created task 3: grandchild"));

    let grandchild = task_file(&repo_root, "3");
    assert_eq!(grandchild["parent_task"].as_str().unwrap_or_default(), "2");
    let refs = string_array_at(&grandchild, &["context", "refs"]);
    assert!(refs.contains(&"README.md"));
    assert!(refs.contains(&"docs/child.md"));
    assert_eq!(
        string_array_at(&grandchild, &["context", "guidance"]),
        vec!["root guidance", "child guidance"]
    );
}

#[test]
fn task_create_applies_default_template_then_explicit_template_overlay() {
    let repo_root = unique_temp_dir("task-create-template-overlay");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    write_template(
        &repo_root,
        "default",
        r#"
description = "default description"
planned_work = ["default work"]

[context]
refs = ["README.md"]
guidance = ["default guidance"]

[[acceptance]]
id = "check"
type = "check"
description = "run tests"
command = "cargo test"
"#,
    );
    write_template(
        &repo_root,
        "focused",
        r#"
description = "focused description"

[context]
guidance = ["focused guidance"]
"#,
    );

    let output = run_ok(
        &repo_root,
        &["task", "create", "--no-parent", "--template", "focused", "templated", "task"],
    );
    assert!(output.contains("Created task 1: templated task"));

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["description"].as_str().unwrap_or_default(),
        "focused description"
    );
    assert_eq!(
        task["planned_work"]
            .as_array()
            .expect("planned work should exist")
            .iter()
            .map(|value| value.as_str().unwrap_or_default())
            .collect::<Vec<_>>(),
        vec!["default work"]
    );
    assert_eq!(
        task["context"]["refs"]
            .as_array()
            .expect("context refs should exist")
            .iter()
            .map(|value| value.as_str().unwrap_or_default())
            .collect::<Vec<_>>(),
        vec!["README.md"]
    );
    assert_eq!(
        task["context"]["guidance"]
            .as_array()
            .expect("context guidance should exist")
            .iter()
            .map(|value| value.as_str().unwrap_or_default())
            .collect::<Vec<_>>(),
        vec!["focused guidance"]
    );
    assert_eq!(
        task["acceptance"][0]["id"].as_str().unwrap_or_default(),
        "check"
    );
    assert_eq!(
        task["acceptance"][0]["type"].as_str().unwrap_or_default(),
        "check"
    );
}

fn set_rollup_base(repo_root: &Path, base_revision: &str) {
    let path = repo_root.join(".tjj.toml");
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read repo config {}: {err}", path.display()));
    let updated = raw.replace("rollup_base = \"main\"", &format!("rollup_base = \"{base_revision}\""));
    fs::write(&path, updated)
        .unwrap_or_else(|err| panic!("failed to write repo config {}: {err}", path.display()));
}

fn revision_change_id(repo_root: &Path, revset: &str) -> String {
    let output = run_jj(repo_root, &["log", "-r", revset, "--no-graph", "-T", "change_id"]);
    assert!(output.status.success(), "jj log failed: {}", combined_output(&output));
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn bind_task_to_managed_home(repo_root: &Path, task_id: &str) -> PathBuf {
    let workspace_name = format!("task-{task_id}");
    let workspace_root = managed_workspace_path(repo_root, task_id);
    if let Some(parent) = workspace_root.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|err| panic!("failed to create {}: {err}", parent.display()));
    }
    let workspace_root_str = workspace_root.display().to_string();
    let output = run_jj(
        repo_root,
        &["workspace", "add", "--name", &workspace_name, &workspace_root_str],
    );
    assert!(
        output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&output)
    );

    write_workspace_task_id(repo_root, &workspace_name, task_id);
    let mut task = task_file(repo_root, task_id);
    let jj = ensure_table(&mut task, "jj");
    jj.insert("workspace".to_string(), Value::String(workspace_name));
    jj.insert(
        "change_id".to_string(),
        Value::String(current_jj_change_id_in(&workspace_root)),
    );
    write_task_file(repo_root, task_id, &task);
    workspace_root
}


fn establish_jj_baseline(repo_root: &Path, tracked_paths: &[&str]) {
    for path in tracked_paths {
        run_jj_ok(repo_root, &["file", "track", path]);
    }
    run_jj_ok(repo_root, &["describe", "-m", "spec baseline"]);
    run_jj_ok(repo_root, &["new"]);
}

fn wait_until(description: &str, timeout: Duration, mut predicate: impl FnMut() -> bool) {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if predicate() {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("timed out waiting for {description}");
}

fn remove_dir_all_eventually(path: &Path, description: &str) {
    wait_until(description, Duration::from_secs(5), || match fs::remove_dir_all(path) {
        Ok(()) => true,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => true,
        Err(err) if err.kind() == std::io::ErrorKind::DirectoryNotEmpty => false,
        Err(err) => panic!("failed to remove {}: {err}", path.display()),
    });
}

struct WatchGuard {
    repo_root: PathBuf,
}

impl WatchGuard {
    fn start(repo_root: &Path, args: &[&str]) -> Self {
        let mut command = vec!["watch", "start"];
        command.extend_from_slice(args);
        let output = run_ok(repo_root, &command);
        assert!(output.contains("Watcher running: yes"));
        Self {
            repo_root: repo_root.to_path_buf(),
        }
    }

    fn status(&self) -> String {
        combined_output(&run_cli(&self.repo_root, &["watch", "status"]))
    }
}

impl Drop for WatchGuard {
    fn drop(&mut self) {
        let _ = run_cli(&self.repo_root, &["watch", "stop"]);
    }
}

#[test]
fn archived_try_promotion_restores_archived_content_and_updates_task_binding() {
    let repo_root = unique_temp_dir("archived-try");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["try", "alpha", "path"]);
    write_file(&repo_root, "trial.txt", "alpha try\n");

    let second_try = run_ok(&repo_root, &["try", "beta", "path"]);
    assert!(second_try.contains("Archived try: 1"));

    let archived = archived_try_entry(&repo_root, "1", "1");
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

    let task_one = task_file(&repo_root, "1");
    let archived_tries = task_one["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array");
    assert_eq!(archived_tries.len(), 2);
    assert_eq!(archived_tries[0]["id"].as_str().unwrap_or_default(), "1");
    assert_eq!(archived_tries[1]["id"].as_str().unwrap_or_default(), "2");
    let task_show = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(task_show.contains("Archived tries: 2"));

    run_ok(&repo_root, &["do", "--this"]);
    run_ok(&repo_root, &["done"]);

    run_ok(&repo_root, &["task", "create", "second", "task", "--no-parent"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["try", "second-one"]);
    write_file(&repo_root, "second.txt", "task two\n");
    run_ok(&repo_root, &["try", "second-two"]);

    let task_two = task_file(&repo_root, "2");
    let archived_tries = task_two["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array");
    assert_eq!(archived_tries.len(), 1);
    assert_eq!(archived_tries[0]["id"].as_str().unwrap_or_default(), "1");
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
fn task_start_from_non_home_workspace_creates_dedicated_task_home() {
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
    assert!(start_output.contains("Started task 2 in workspace task-2"));
    assert!(start_output.contains("Workspace: task-2"));

    let sibling_status = run_ok_in(&sibling, &["task", "status"]);
    assert!(sibling_status.contains("No active tjj task for workspace: sibling"));

    let task_home = managed_workspace_path(&repo_root, "2");
    assert!(task_home.exists());

    let home_status = run_ok_in(&task_home, &["task", "status"]);
    assert!(home_status.contains("Workspace: task-2"));
    assert!(home_status.contains("Active task: 2"));

    let default_status = run_ok(&repo_root, &["task", "status"]);
    assert!(default_status.contains("Workspace: default"));
    assert!(default_status.contains("Active task: 1"));

    let task_two = task_file(&repo_root, "2");
    assert_eq!(task_two["jj"]["workspace"].as_str().unwrap_or_default(), "task-2");
}

#[test]
fn task_start_reuses_existing_task_home_instead_of_rebinding_current_workspace() {
    let repo_root = unique_temp_dir("workspace-rebind-exclusive");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "default", "workspace"]);

    let sibling = repo_root.join("sibling");
    let add_output = run_jj(&repo_root, &["workspace", "add", "sibling"]);
    assert!(
        add_output.status.success(),
        "jj workspace add failed: {}",
        combined_output(&add_output)
    );

    let start_output = run_ok_in(&sibling, &["task", "start", "1"]);
    assert!(start_output.contains("Started task 1 in workspace default"));

    let default_status = run_ok(&repo_root, &["task", "status"]);
    assert!(default_status.contains("Workspace: default"));
    assert!(default_status.contains("Active task: 1"));

    let sibling_status = run_ok_in(&sibling, &["task", "status"]);
    assert!(sibling_status.contains("No active tjj task for workspace: sibling"));

    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "default")),
        "1"
    );
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "sibling")),
        ""
    );

    let task = task_file(&repo_root, "1");
    assert_eq!(task["jj"]["workspace"].as_str().unwrap_or_default(), "default");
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

    assert_ne!(task_status(&repo_root, "1"), "accepted");

    let task_show = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(task_show.contains("Do checkpoints: 1"));
    assert!(task_show.contains("Latest do checkpoint:"));
    assert!(task_show.contains("- description: checkpoint contract"));
}

#[test]
fn task_accept_with_no_contract_accepts_task_and_records_note() {
    let repo_root = unique_temp_dir("accept-no-contract");
    init_started_task(&repo_root, "1");

    let output = run_ok(&repo_root, &["task", "accept", "1", "--note", "ship it"]);
    assert!(output.contains("Task accept result: 1"));
    assert!(output.contains("Accepted: yes"));
    assert!(output.contains("Accept note: ship it"));
    assert!(output.contains("Checks:"));
    assert!(output.contains("- none"));

    let task = task_file(&repo_root, "1");
    assert_eq!(task_status(&repo_root, "1"), "accepted");
    assert_eq!(task["closeout"]["notes"].as_str().unwrap_or_default(), "ship it");
    assert!(!task["closeout"]["accepted_at"].as_str().unwrap_or_default().is_empty());
}

#[test]
fn accepted_tasks_reject_new_do_and_try_execution() {
    let repo_root = unique_temp_dir("accepted-task-local-lockout");
    init_started_task(&repo_root, "1");

    let accepted = run_ok(&repo_root, &["task", "accept", "1"]);
    assert!(accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "1"), "accepted");

    let do_output = run_err(&repo_root, &["do", "post-accept"]);
    assert!(do_output.contains("task 1 is accepted and cannot accept new local execution"));

    let try_output = run_err(&repo_root, &["try", "post-accept"]);
    assert!(try_output.contains("task 1 is accepted and cannot accept new local execution"));
}

#[test]
fn task_accept_requires_descendants_to_be_rolled_up_first() {
    let repo_root = unique_temp_dir("accept-live-descendants");
    init_started_task(&repo_root, "1");

    let child_output = run_ok(&repo_root, &["task", "create", "child"]);
    assert!(child_output.contains("Created task 2: child"));
    run_ok(&repo_root, &["task", "start", "2"]);

    let grandchild_output = run_ok(&repo_root, &["task", "create", "grandchild"]);
    assert!(grandchild_output.contains("Created task 3: grandchild"));
    run_ok(&repo_root, &["task", "start", "3"]);
    run_ok(&repo_root, &["do", "grandchild", "work"]);
    run_ok(&repo_root, &["done"]);

    let parent_blocked = run_err(&repo_root, &["task", "accept", "1"]);
    assert!(parent_blocked.contains("Task 1 still has live descendant tasks: 2, 3"));

    let child_blocked = run_err(&repo_root, &["task", "accept", "2"]);
    assert!(child_blocked.contains("Task 2 still has live descendant tasks: 3"));

    let grandchild_accepted = run_ok(&repo_root, &["task", "accept", "3"]);
    assert!(grandchild_accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "3"), "accepted");

    let child_still_blocked = run_err(&repo_root, &["task", "accept", "2"]);
    assert!(child_still_blocked.contains("Task 2 still has live descendant tasks: 3"));

    let rollup_grandchild = run_ok(&repo_root, &["rollup", "3"]);
    assert!(rollup_grandchild.contains("Included tasks: 3"));

    let child_accepted = run_ok(&repo_root, &["task", "accept", "2"]);
    assert!(child_accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "2"), "accepted");

    let parent_still_blocked = run_err(&repo_root, &["task", "accept", "1"]);
    assert!(parent_still_blocked.contains("Task 1 still has live descendant tasks: 2"));

    let rollup_child = run_ok(&repo_root, &["rollup", "2"]);
    assert!(rollup_child.contains("Included tasks: 2"));

    let parent_accepted = run_ok(&repo_root, &["task", "accept", "1"]);
    assert!(parent_accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "1"), "accepted");
}

#[test]
fn task_accept_runs_required_checks_and_marks_them_passed() {
    let repo_root = unique_temp_dir("accept-check");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("prog".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("check contract".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf check-ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_ok(&repo_root, &["task", "accept", "1"]);
    assert!(output.contains("Accepted: yes"));
    assert!(output.contains("- passed: prog"));

    let task = task_file(&repo_root, "1");
    assert_eq!(task_status(&repo_root, "1"), "accepted");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "passed"
    );
}

#[test]
fn task_accept_reports_failed_checks_without_accepting() {
    let repo_root = unique_temp_dir("accept-failed-check");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("failing check".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("exit 7".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_err(&repo_root, &["task", "accept", "1"]);
    assert!(output.contains("Task accept result: 1"));
    assert!(output.contains("Accepted: no"));
    assert!(output.contains("Checks:"));
    assert!(output.contains("- failed: check"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "failed"
    );
}

#[test]
fn task_check_runs_checks_without_closing_task() {
    let repo_root = unique_temp_dir("task-check");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("smoke check".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf check-ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_ok(&repo_root, &["task", "check", "1"]);
    assert!(output.contains("Task check result: 1"));
    assert!(output.contains("- passed: check"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");
}

#[test]
fn task_status_reports_no_active_workspace_cleanly() {
    let repo_root = unique_temp_dir("task-status-no-active");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let output = run_ok(&repo_root, &["task", "status"]);
    assert_eq!(output.trim(), "No active tjj task for workspace: default");
}

#[test]
fn task_status_and_show_use_acceptance_language_and_surface_live_subtasks() {
    let repo_root = unique_temp_dir("task-status-show-acceptance-language");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("status contract".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );
    let child_output = run_ok(&repo_root, &["task", "create", "child"]);
    assert!(child_output.contains("Created task 2: child"));

    let status_output = run_ok(&repo_root, &["task", "status"]);
    assert!(status_output.contains("Acceptance contract summary:"));
    assert!(status_output.contains("Open acceptance-contract items:"));
    assert!(status_output.contains("Live subtasks:"));
    assert!(status_output.contains("- 2 child (planned)"));

    let show_output = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(show_output.contains("Acceptance contract:"));
    assert!(show_output.contains("- [check] check: status contract command=printf ok status=pending"));
    assert!(show_output.contains("Live subtasks:"));
    assert!(show_output.contains("- 2 child (planned)"));
}

#[test]
fn task_status_and_show_surface_rolled_up_descendants_separately() {
    let repo_root = unique_temp_dir("task-view-rolled-up-descendants");
    init_started_task(&repo_root, "1");

    run_ok(&repo_root, &["task", "create", "child", "two"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["do", "child", "two"]);
    run_ok(&repo_root, &["done"]);
    run_ok(&repo_root, &["task", "accept", "2"]);

    run_ok(&repo_root, &["task", "start", "1"]);
    run_ok(&repo_root, &["task", "create", "child", "three"]);
    run_ok(&repo_root, &["task", "start", "3"]);
    run_ok(&repo_root, &["do", "child", "three"]);
    run_ok(&repo_root, &["done"]);
    run_ok(&repo_root, &["task", "accept", "3"]);

    run_ok(&repo_root, &["rollup", "2", "3"]);
    run_ok(&repo_root, &["task", "start", "1"]);

    let status_output = run_ok(&repo_root, &["task", "status"]);
    assert!(status_output.contains("Live subtasks:"));
    assert!(status_output.contains("- (none)"));
    assert!(status_output.contains("Rolled-up descendants:"));
    assert!(status_output.contains("- 2 child two (rolled_up)"));
    assert!(status_output.contains("- 3 child three (rolled_up)"));

    let show_output = run_ok(&repo_root, &["task", "show", "1"]);
    assert!(show_output.contains("Live subtasks:"));
    assert!(show_output.contains("- (none)"));
    assert!(show_output.contains("Rolled-up descendants:"));
    assert!(show_output.contains("- 2 child two (rolled_up)"));
    assert!(show_output.contains("- 3 child three (rolled_up)"));
}

#[test]
fn task_review_renders_packet_without_signing() {
    let repo_root = unique_temp_dir("task-review");
    init_started_task(&repo_root, "1");
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["review the current task state"],
        vec!["capture a clean packet"],
    );
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_ok(&repo_root, &["task", "review", "1", "review"]);
    assert!(output.contains("Task review packet: 1"));
    assert!(output.contains("Review: review"));
    assert!(output.contains("Reviewed refs:"));
    assert!(output.contains("- README.md"));
    assert!(!audit_artifact_path(&repo_root, "1", "review").exists());
}

#[test]
fn task_review_rejects_non_review_items() {
    let repo_root = unique_temp_dir("task-review-non-review");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("check".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("not a review".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_err(&repo_root, &["task", "review", "1", "check"]);
    assert!(output.contains("item is not a review: check"));
}

#[test]
fn task_contract_mutation_without_replacement_is_rejected() {
    let repo_root = unique_temp_dir("task-contract-mutation");
    init_started_task(&repo_root, "1");

    let mut task = task_file(&repo_root, "1");
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "description".to_string(),
        Value::String("tampered task contract".to_string()),
    );
    let path = repo_root.join(".tjj").join("tasks").join("1.toml");
    fs::write(&path, task.to_string())
        .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", path.display()));

    let output = run_err(&repo_root, &["task", "show", "1"]);
    assert!(output.contains("task contract mutated after creation: 1"));
}

#[test]
fn task_accept_stays_pending_until_required_review_is_signed() {
    let repo_root = unique_temp_dir("accept-review");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["compare against README contract"],
        vec!["update implementation", "re-run audit"],
    );
    set_task_acceptance(
        &repo_root,
        "1",
        vec![
            Value::Table(
                [
                    ("id".to_string(), Value::String("prog".to_string())),
                    ("type".to_string(), Value::String("check".to_string())),
                    (
                        "description".to_string(),
                        Value::String("check contract".to_string()),
                    ),
                    (
                        "command".to_string(),
                        Value::String("printf ok".to_string()),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
            Value::Table(
                [
                    ("id".to_string(), Value::String("review".to_string())),
                    ("type".to_string(), Value::String("review".to_string())),
                    (
                        "description".to_string(),
                        Value::String("manual review".to_string()),
                    ),
                    (
                        "reviewer_profile".to_string(),
                        Value::String("spark-reviewer".to_string()),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
        ],
    );

    let blocked = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &signoff_env);
    assert!(blocked.contains("Accepted: no"));
    assert!(blocked.contains("- passed: prog"));
    assert!(blocked.contains("Missing reviews:"));
    assert!(blocked.contains("- review"));
    assert!(blocked.contains("Task review packet: 1"));

    let task = task_file(&repo_root, "1");
    assert_ne!(task_status(&repo_root, "1"), "accepted");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "passed"
    );
    assert_eq!(
        task["acceptance"][1]["status"].as_str().unwrap_or_default(),
        "pending"
    );

    let signoff_output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "looks good",
            "--verdict",
            "pass",
        ],
        &signoff_env,
    ));
    assert!(signoff_output.contains("Task signoff result: 1"));
    assert!(signoff_output.contains("Task: 1 spec task"));
    assert!(signoff_output.contains("Task status: planned"));
    assert!(signoff_output.contains("Review: review"));
    assert!(signoff_output.contains("Review description: manual review"));
    assert!(signoff_output.contains("JJ change:"));
    assert!(signoff_output.contains("Reviewed refs:"));
    assert!(signoff_output.contains("- README.md"));
    assert!(signoff_output.contains("Context guidance:"));
    assert!(signoff_output.contains("- compare against README contract"));
    assert!(signoff_output.contains("Planned work:"));
    assert!(signoff_output.contains("- update implementation"));
    assert!(signoff_output.contains("Reviewer summary:"));
    assert!(signoff_output.contains("- looks good"));
    assert!(audit_artifact_path(&repo_root, "1", "review").exists());

    let accepted = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &["task", "accept", "1", "--note", "accepted"],
        &signoff_env,
    ));
    assert!(accepted.contains("Accepted: yes"));
    assert_eq!(task_status(&repo_root, "1"), "accepted");

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["acceptance"][1]["status"].as_str().unwrap_or_default(),
        "passed"
    );
    assert_eq!(task["closeout"]["notes"].as_str().unwrap_or_default(), "accepted");
}

#[test]
fn task_accept_rejects_tampered_review_signoff() {
    let repo_root = unique_temp_dir("accept-tampered-signoff");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "looks good",
            "--verdict",
            "pass",
        ],
        &signoff_env,
    );
    let mut artifact = read_audit_artifact(&repo_root, "1", "review");
    artifact["summary"] = JsonValue::String("tampered".to_string());
    write_audit_artifact(&repo_root, "1", "review", &artifact);

    let blocked = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &signoff_env);
    assert!(blocked.contains("Accepted: no"));
    assert!(blocked.contains("Missing reviews:"));
    assert!(blocked.contains("- review"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");

    let task = task_file(&repo_root, "1");
    assert_eq!(
        task["acceptance"][0]["status"].as_str().unwrap_or_default(),
        "pending"
    );
}

#[test]
fn task_accept_rejects_stale_pass_signoff_after_task_state_changes() {
    let repo_root = unique_temp_dir("accept-stale-signoff");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "looks good",
            "--verdict",
            "pass",
        ],
        &signoff_env,
    );

    let reviewed_change_id = task_change_id(&repo_root, "1");
    run_jj_ok(&repo_root, &["describe", "-m", "post-audit change"]);
    run_jj_ok(&repo_root, &["new"]);

    let changed_change_id = current_jj_change_id(&repo_root);
    assert_ne!(reviewed_change_id, changed_change_id);

    let mut task = task_file(&repo_root, "1");
    let jj = ensure_table(&mut task, "jj");
    jj.insert("change_id".to_string(), Value::String(changed_change_id));
    write_task_file(&repo_root, "1", &task);

    let blocked = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &signoff_env);
    assert!(blocked.contains("Accepted: no"));
    assert!(blocked.contains("Missing reviews:"));
    assert!(blocked.contains("- review"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");
}

#[test]
fn task_accept_rejects_pass_signoff_after_review_contract_drift() {
    let repo_root = unique_temp_dir("accept-review-contract-drift");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "looks good",
            "--verdict",
            "pass",
        ],
        &signoff_env,
    );

    let mut task = task_file(&repo_root, "1");
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "description".to_string(),
        Value::String("materially changed task contract".to_string()),
    );
    write_task_file(&repo_root, "1", &task);

    let blocked = run_err_with_owned_env(&repo_root, &["task", "accept", "1"], &signoff_env);
    assert!(blocked.contains("Accepted: no"));
    assert!(blocked.contains("Missing reviews:"));
    assert!(blocked.contains("- review"));
    assert_ne!(task_status(&repo_root, "1"), "accepted");
}

#[test]
fn task_signoff_fail_writes_separate_feedback_archive() {
    let repo_root = unique_temp_dir("signoff-fail-feedback");
    init_started_task(&repo_root, "1");
    write_secret(&repo_root, "signoff-secret\n");
    let signoff_env = signoff_env(&repo_root);
    set_task_context_refs(&repo_root, "1", vec!["README.md"]);
    set_task_guidance_and_planned_work(
        &repo_root,
        "1",
        vec!["capture failure reasons cleanly"],
        vec!["add regression coverage"],
    );
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("review".to_string())),
                ("type".to_string(), Value::String("review".to_string())),
                (
                    "description".to_string(),
                    Value::String("manual review".to_string()),
                ),
                (
                    "reviewer_profile".to_string(),
                    Value::String("spark-reviewer".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = combined_output(&run_ok_with_owned_env(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "review",
            "--summary",
            "missing regression test coverage",
            "--verdict",
            "fail",
        ],
        &signoff_env,
    ));
    assert!(output.contains("Verdict: fail"));
    assert!(output.contains("Reviewer summary:"));
    assert!(output.contains("- missing regression test coverage"));
    assert!(!audit_artifact_path(&repo_root, "1", "review").exists());

    let failure_dir = audit_failure_dir(&repo_root, "1", "review");
    let entries = fs::read_dir(&failure_dir)
        .unwrap_or_else(|err| panic!("failed to read failure dir {}: {err}", failure_dir.display()))
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 1);
}

#[test]
fn task_signoff_rejects_non_review_items() {
    let repo_root = unique_temp_dir("signoff-non-review");
    init_started_task(&repo_root, "1");
    set_task_acceptance(
        &repo_root,
        "1",
        vec![Value::Table(
            [
                ("id".to_string(), Value::String("prog".to_string())),
                ("type".to_string(), Value::String("check".to_string())),
                (
                    "description".to_string(),
                    Value::String("check contract".to_string()),
                ),
                (
                    "command".to_string(),
                    Value::String("printf ok".to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )],
    );

    let output = run_err(
        &repo_root,
        &[
            "task",
            "signoff",
            "1",
            "prog",
            "--summary",
            "should fail",
        ],
    );
    assert!(output.contains("item is not a review: prog"));
}

#[test]
fn template_create_and_show_keep_paths_on_stdout_and_guidance_on_stderr() {
    let repo_root = unique_temp_dir("template-stdout-stderr");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let create = run_cli(&repo_root, &["template", "create", "review"]);
    assert!(create.status.success(), "{}", combined_output(&create));
    let create_stdout = String::from_utf8_lossy(&create.stdout);
    let create_stderr = String::from_utf8_lossy(&create.stderr);
    assert_eq!(
        create_stdout.trim(),
        normalized_path_string(&repo_root.join(".tjj").join("templates").join("review.toml"))
    );
    assert!(create_stderr.contains("Created template `review`"));
    assert!(create_stderr.contains("tjj template show review --open"));

    let show = run_cli(&repo_root, &["template", "show", "review"]);
    assert!(show.status.success(), "{}", combined_output(&show));
    let show_stdout = String::from_utf8_lossy(&show.stdout);
    let show_stderr = String::from_utf8_lossy(&show.stderr);
    assert_eq!(
        show_stdout.trim(),
        normalized_path_string(&repo_root.join(".tjj").join("templates").join("review.toml"))
    );
    assert!(show_stderr.contains("Resolved template `review`"));
    assert!(show_stderr.contains("tjj template show review --open"));
}

#[test]
fn template_open_prefers_visual_over_editor() {
    let repo_root = unique_temp_dir("template-open-editor-order");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let marker = repo_root.join("editor-marker.txt");
    let visual = repo_root.join("visual.sh");
    let editor = repo_root.join("editor.sh");
    write_executable_script(
        &visual,
        "#!/bin/sh\nprintf 'VISUAL:%s\\n' \"$1\" >> \"$MARKER_FILE\"\n",
    );
    write_executable_script(
        &editor,
        "#!/bin/sh\nprintf 'EDITOR:%s\\n' \"$1\" >> \"$MARKER_FILE\"\n",
    );

    let marker_value = marker.display().to_string();
    let visual_value = visual.display().to_string();
    let editor_value = editor.display().to_string();
    let output = run_ok_with_env(
        &repo_root,
        &["template", "show", "default", "--open"],
        &[
            ("MARKER_FILE", &marker_value),
            ("VISUAL", &visual_value),
            ("EDITOR", &editor_value),
        ],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stdout.trim(),
        normalized_path_string(&repo_root.join(".tjj").join("templates").join("default.toml"))
    );
    assert!(stderr.contains("Opening template `default` with VISUAL/EDITOR."));

    let marker_contents = fs::read_to_string(&marker)
        .unwrap_or_else(|err| panic!("failed to read marker {}: {err}", marker.display()));
    assert!(marker_contents.contains("VISUAL:"));
    assert!(!marker_contents.contains("EDITOR:"));
    assert!(marker_contents.contains(
        &normalized_path_string(&repo_root.join(".tjj").join("templates").join("default.toml"))
    ));
}

#[test]
fn task_cancel_deletes_draft_tasks_without_history() {
    let repo_root = unique_temp_dir("cancel-draft-delete");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    run_ok(&repo_root, &["task", "create", "draft", "task"]);

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Task cancel result: 1"));
    assert!(output.contains("Deleted: yes"));
    assert!(output.contains("Archived: no"));

    assert!(!repo_root.join(".tjj").join("tasks").join("1.toml").exists());
    assert!(!repo_root
        .join(".tjj")
        .join("tasks")
        .join("archive")
        .join("1.toml")
        .exists());
}

#[test]
fn task_cancel_archives_history_bearing_tasks_and_clears_runtime_bindings() {
    let repo_root = unique_temp_dir("cancel-archive-history");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "cancelable", "work"]);

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(output.contains("Cleared workspaces: default"));

    let archived_path = repo_root
        .join(".tjj")
        .join("tasks")
        .join("archive")
        .join("1.toml");
    assert!(!repo_root.join(".tjj").join("tasks").join("1.toml").exists());
    assert!(archived_path.exists());

    let archived = {
        let raw = fs::read_to_string(&archived_path).unwrap_or_else(|err| {
            panic!("failed to read archived task {}: {err}", archived_path.display())
        });
        raw.parse::<Value>().unwrap_or_else(|err| {
            panic!(
                "failed to parse archived task {}: {err}",
                archived_path.display()
            )
        })
    };
    assert_eq!(archived["status"].as_str().unwrap_or_default(), "canceled");
    assert!(!archived["closeout"]["canceled_at"].as_str().unwrap_or_default().is_empty());
    assert!(!archived["closeout"]["archived_at"].as_str().unwrap_or_default().is_empty());

    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "default")),
        ""
    );
    assert!(!local_state_path(&repo_root, "default").exists());
    assert!(!lease_state_path(&repo_root, "default").exists());
}

#[test]
fn task_cancel_no_archive_forces_delete_even_with_history() {
    let repo_root = unique_temp_dir("cancel-no-archive");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "force", "delete"]);

    let output = run_ok(&repo_root, &["task", "cancel", "1", "--no-archive"]);
    assert!(output.contains("Deleted: yes"));
    assert!(output.contains("Archived: no"));

    assert!(!repo_root.join(".tjj").join("tasks").join("1.toml").exists());
    assert!(!repo_root
        .join(".tjj")
        .join("tasks")
        .join("archive")
        .join("1.toml")
        .exists());
    assert_eq!(
        read_workspace_task_id_from_path(&workspace_state_path(&repo_root, "default")),
        ""
    );
}

#[test]
fn task_cancel_cascades_regular_behavior_through_descendants() {
    let repo_root = unique_temp_dir("cancel-cascade");
    init_started_task(&repo_root, "1");
    run_ok(&repo_root, &["do", "parent", "history"]);
    write_file(&repo_root, "parent.txt", "parent\n");
    run_ok(&repo_root, &["done"]);

    run_ok(&repo_root, &["task", "create", "child"]);
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["do", "child", "history"]);
    write_file(&repo_root, "child.txt", "child\n");
    run_ok(&repo_root, &["done"]);

    let grandchild_output = run_ok(&repo_root, &["task", "create", "grandchild"]);
    assert!(grandchild_output.contains("Created task 3: grandchild"));

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Task cancel result: 1"));
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(output.contains("Cascaded tasks: 3, 2"));

    assert!(
        repo_root
            .join(".tjj")
            .join("tasks")
            .join("archive")
            .join("1.toml")
            .exists()
    );
    assert!(
        repo_root
            .join(".tjj")
            .join("tasks")
            .join("archive")
            .join("2.toml")
            .exists()
    );
    assert!(
        !repo_root.join(".tjj").join("tasks").join("3.toml").exists(),
        "draft descendant should be deleted by regular cancel behavior"
    );
}

#[test]
fn task_cancel_archives_parent_when_descendant_has_history() {
    let repo_root = unique_temp_dir("cancel-parent-archives-on-descendant-history");
    init_started_task(&repo_root, "1");

    let child_output = run_ok(&repo_root, &["task", "create", "child"]);
    assert!(child_output.contains("Created task 2: child"));
    run_ok(&repo_root, &["task", "start", "2"]);
    run_ok(&repo_root, &["do", "child", "history"]);
    write_file(&repo_root, "child.txt", "child\n");
    run_ok(&repo_root, &["done"]);

    let output = run_ok(&repo_root, &["task", "cancel", "1"]);
    assert!(output.contains("Task cancel result: 1"));
    assert!(output.contains("Deleted: no"));
    assert!(output.contains("Archived: yes"));
    assert!(output.contains("Cascaded tasks: 2"));

    let parent_archived = archived_task_file(&repo_root, "1");
    let child_archived = archived_task_file(&repo_root, "2");
    assert_eq!(parent_archived["status"].as_str().unwrap_or_default(), "canceled");
    assert_eq!(child_archived["status"].as_str().unwrap_or_default(), "canceled");
    assert!(!parent_archived["closeout"]["archived_at"].as_str().unwrap_or_default().is_empty());
    assert!(!child_archived["closeout"]["archived_at"].as_str().unwrap_or_default().is_empty());
}

#[test]
fn rollup_rejects_open_tasks() {
    let repo_root = unique_temp_dir("rollup-open-task");
    init_started_task(&repo_root, "1");

    let output = run_err(&repo_root, &["rollup", "1"]);
    assert!(output.contains("task 1 is not accepted and cannot be rolled up"));
}

#[test]
fn rollup_rejects_accepted_parent_with_unrolled_descendants() {
    let repo_root = unique_temp_dir("rollup-unrolled-descendants");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "child.txt", "base\n");
    establish_jj_baseline(&repo_root, &["child.txt"]);

    run_ok(&repo_root, &["task", "create", "child"]);
    let child_home = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in(&child_home, &["do", "child", "work"]);
    fs::write(child_home.join("child.txt"), "child rolled content\n")
        .expect("failed to write child task content");
    run_jj_ok_in(&child_home, &["describe", "-m", "child work"]);
    run_ok_in(&child_home, &["done"]);
    run_ok(&repo_root, &["task", "accept", "2"]);

    let mut parent = task_file(&repo_root, "1");
    let root = parent
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert("status".to_string(), Value::String("accepted".to_string()));
    let closeout = ensure_table(&mut parent, "closeout");
    closeout.insert(
        "accepted_at".to_string(),
        Value::String("2026-04-11T00:00:00Z".to_string()),
    );
    write_task_file(&repo_root, "1", &parent);

    let output = run_err(&repo_root, &["rollup", "1"]);
    assert!(output.contains("task 1 still has live descendant tasks that must be rolled up first: 2"));
}

#[test]
fn rollup_folds_accepted_siblings_into_open_parent_and_archives_sources() {
    let repo_root = unique_temp_dir("rollup-into-parent");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "child2.txt", "base child2\n");
    write_file(&repo_root, "child3.txt", "base child3\n");
    establish_jj_baseline(&repo_root, &["child2.txt", "child3.txt"]);

    run_ok(&repo_root, &["task", "create", "child", "two"]);
    let child_two_home = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in(&child_two_home, &["do", "child", "two"]);
    fs::write(child_two_home.join("child2.txt"), "rolled child 2\n")
        .expect("failed to write child two content");
    run_jj_ok_in(&child_two_home, &["describe", "-m", "child two"]);
    run_ok_in(&child_two_home, &["done"]);
    run_ok(&repo_root, &["task", "accept", "2"]);

    run_ok(&repo_root, &["task", "create", "child", "three"]);
    let child_three_home = bind_task_to_managed_home(&repo_root, "3");
    run_ok_in(&child_three_home, &["do", "child", "three"]);
    fs::write(child_three_home.join("child3.txt"), "rolled child 3\n")
        .expect("failed to write child three content");
    run_jj_ok_in(&child_three_home, &["describe", "-m", "child three"]);
    run_ok_in(&child_three_home, &["done"]);
    run_ok(&repo_root, &["task", "accept", "3"]);

    let output = run_ok(&repo_root, &["rollup", "2", "3"]);
    assert!(output.contains("Included tasks: 2, 3"));
    assert!(output.contains("Target task: 1"));
    assert!(output.contains("Archived tasks:"));
    assert!(output.contains("- 2"));
    assert!(output.contains("- 3"));

    assert_eq!(
        fs::read_to_string(repo_root.join("child2.txt")).expect("failed to read child2.txt"),
        "rolled child 2\n"
    );
    assert_eq!(
        fs::read_to_string(repo_root.join("child3.txt")).expect("failed to read child3.txt"),
        "rolled child 3\n"
    );

    let archived_two = archived_task_file(&repo_root, "2");
    let archived_three = archived_task_file(&repo_root, "3");
    let rollup_id = archived_two["closeout"]["rollup_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert_eq!(archived_two["status"].as_str().unwrap_or_default(), "rolled_up");
    assert_eq!(archived_three["status"].as_str().unwrap_or_default(), "rolled_up");
    assert!(!rollup_id.is_empty());
    assert_eq!(
        archived_three["closeout"]["rollup_id"].as_str().unwrap_or_default(),
        rollup_id
    );

    let record = rollup_record(&repo_root);
    assert_eq!(
        record["target_task_id"].as_str().unwrap_or_default(),
        "1"
    );
    assert_eq!(
        record["task_ids"]
            .as_array()
            .expect("task_ids should be an array")
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>(),
        vec!["2", "3"]
    );
}

#[test]
fn rollup_archives_accepted_top_level_tasks_onto_configured_base() {
    let repo_root = unique_temp_dir("rollup-onto-base");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);
    write_file(&repo_root, "task1.txt", "base one\n");
    write_file(&repo_root, "task2.txt", "base two\n");
    establish_jj_baseline(&repo_root, &["task1.txt", "task2.txt"]);
    let rollup_base = revision_change_id(&repo_root, "@-");
    set_rollup_base(&repo_root, &rollup_base);

    run_ok(&repo_root, &["task", "create", "--no-parent", "task", "one"]);
    let task_one_home = bind_task_to_managed_home(&repo_root, "1");
    run_ok_in(&task_one_home, &["do", "task", "one"]);
    fs::write(task_one_home.join("task1.txt"), "rolled top task one\n")
        .expect("failed to write task one content");
    run_jj_ok_in(&task_one_home, &["describe", "-m", "task one"]);
    run_ok_in(&task_one_home, &["done"]);
    run_ok(&repo_root, &["task", "accept", "1"]);

    run_ok(&repo_root, &["task", "create", "--no-parent", "task", "two"]);
    let task_two_home = bind_task_to_managed_home(&repo_root, "2");
    run_ok_in(&task_two_home, &["do", "task", "two"]);
    fs::write(task_two_home.join("task2.txt"), "rolled top task two\n")
        .expect("failed to write task two content");
    run_jj_ok_in(&task_two_home, &["describe", "-m", "task two"]);
    run_ok_in(&task_two_home, &["done"]);
    run_ok(&repo_root, &["task", "accept", "2"]);

    let output = run_ok(&repo_root, &["rollup", "1", "2"]);
    assert!(output.contains(&format!("Base: {rollup_base}")));

    let record = rollup_record(&repo_root);
    assert_eq!(
        record["base_revision"].as_str().unwrap_or_default(),
        rollup_base
    );
    assert_eq!(
        record
            .get("target_task_id")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        ""
    );
    let workspace_root = PathBuf::from(
        record["workspace_root"]
            .as_str()
            .expect("workspace_root should be recorded"),
    );
    assert_eq!(
        fs::read_to_string(workspace_root.join("task1.txt")).expect("failed to read rolled task1"),
        "rolled top task one\n"
    );
    assert_eq!(
        fs::read_to_string(workspace_root.join("task2.txt")).expect("failed to read rolled task2"),
        "rolled top task two\n"
    );

    assert_eq!(
        archived_task_file(&repo_root, "1")["status"]
            .as_str()
            .unwrap_or_default(),
        "rolled_up"
    );
    assert_eq!(
        archived_task_file(&repo_root, "2")["status"]
            .as_str()
            .unwrap_or_default(),
        "rolled_up"
    );
}

#[test]
fn watcher_restores_unauthorized_protected_changes_and_records_restore() {
    let repo_root = unique_temp_dir("watch-unauthorized-restore");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "protected.txt", "base\n");
    establish_jj_baseline(&repo_root, &["protected.txt"]);

    run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);

    write_file(&repo_root, "protected.txt", "unauthorized\n");
    write_file(&repo_root, "notes.txt", "unprotected\n");

    wait_until(
        "watcher to restore protected path",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "protected.txt").as_deref() == Some("base\n"),
    );

    assert_eq!(read_file(&repo_root, "notes.txt"), "unprotected\n");

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Protected writes authorized: no"));
    assert!(status.contains("Last restore paths: protected.txt"));

    let state = watch_runtime_state(&repo_root, "default");
    assert!(!state["last_restore_at"].as_str().unwrap_or_default().is_empty());
    assert_eq!(
        state["last_restore_paths"]
            .as_array()
            .expect("last_restore_paths should be an array")
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>(),
        vec!["protected.txt"]
    );
}

#[test]
fn watcher_allows_protected_changes_with_matching_task_lease() {
    let repo_root = unique_temp_dir("watch-authorized-lease");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "protected.txt", "base\n");
    establish_jj_baseline(&repo_root, &["protected.txt"]);

    run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    run_ok(&repo_root, &["do", "authorized", "write"]);
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);

    write_file(&repo_root, "protected.txt", "authorized\n");
    thread::sleep(Duration::from_millis(300));

    assert_eq!(read_file(&repo_root, "protected.txt"), "authorized\n");

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Protected writes authorized: yes"));
    assert!(status.contains("Lease task: 1"));
    assert!(!status.contains("Last restore paths: protected.txt"));
}

#[test]
fn watcher_denies_protected_changes_when_lease_task_mismatches_active_task() {
    let repo_root = unique_temp_dir("watch-lease-mismatch");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "protected.txt", "base\n");
    establish_jj_baseline(&repo_root, &["protected.txt"]);

    run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    run_ok(&repo_root, &["do", "mismatched", "lease"]);
    write_workspace_task_id(&repo_root, "default", "2");
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);

    write_file(&repo_root, "protected.txt", "should restore\n");

    wait_until(
        "watcher to restore mismatched protected path",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "protected.txt").as_deref() == Some("base\n"),
    );

    assert_eq!(read_file(&repo_root, "protected.txt"), "base\n");

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Active task: 2"));
    assert!(status.contains("Protected writes authorized: no"));
    assert!(status.contains("Lease task: 1"));
    assert!(status.contains("Last restore paths: protected.txt"));
}

#[test]
fn watcher_applies_session_additions_and_ignores() {
    let repo_root = unique_temp_dir("watch-session-overlays");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "added.txt", "base add\n");
    write_file(&repo_root, "ignored.txt", "base ignore\n");
    establish_jj_baseline(&repo_root, &["added.txt", "ignored.txt"]);

    run_ok(&repo_root, &["watch", "add", "ignored.txt"]);
    let watch = WatchGuard::start(
        &repo_root,
        &["--poll-ms", "50", "--add", "added.txt", "--ignore", "ignored.txt"],
    );

    write_file(&repo_root, "added.txt", "restore me\n");
    write_file(&repo_root, "ignored.txt", "keep me\n");

    wait_until(
        "watcher to restore session-added protected path",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "added.txt").as_deref() == Some("base add\n"),
    );

    assert_eq!(read_file(&repo_root, "ignored.txt"), "keep me\n");

    let status = watch.status();
    assert!(status.contains("Watcher running: yes"));
    assert!(status.contains("Session additions: added.txt"));
    assert!(status.contains("Session ignores: ignored.txt"));
    assert!(status.contains("Last restore paths: added.txt"));
}

#[test]
fn watch_scope_commands_use_explicit_scope_rendering() {
    let repo_root = unique_temp_dir("watch-scope-rendering");
    run_ok(&repo_root, &["init", "--vcs", "jj"]);

    let add_output = run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    assert!(add_output.contains("Updated protected watch scopes."));
    assert!(add_output.contains("Protected watch scopes:"));
    assert!(add_output.contains("- protected.txt"));

    let list_output = run_ok(&repo_root, &["watch", "list"]);
    assert!(list_output.contains("Protected watch scopes:"));
    assert!(list_output.contains("- protected.txt"));

    let remove_output = run_ok(&repo_root, &["watch", "remove", "protected.txt"]);
    assert!(remove_output.contains("Updated protected watch scopes."));
    assert!(remove_output.contains("Protected watch scopes:"));
}

#[test]
fn watcher_fails_closed_when_tjj_state_directory_is_deleted() {
    let repo_root = unique_temp_dir("watch-fail-closed");
    init_started_task(&repo_root, "1");
    write_file(&repo_root, "protected.txt", "base\n");
    establish_jj_baseline(&repo_root, &["protected.txt"]);

    run_ok(&repo_root, &["watch", "add", "protected.txt"]);
    let watch = WatchGuard::start(&repo_root, &["--poll-ms", "50"]);
    wait_until(
        "watcher to report running before .tjj deletion",
        Duration::from_secs(5),
        || watch.status().contains("Watcher running: yes"),
    );

    remove_dir_all_eventually(
        &repo_root.join(".tjj"),
        "removing .tjj while watcher is active",
    );
    write_file(&repo_root, "protected.txt", "unauthorized after delete\n");

    wait_until(
        "watcher to restore protected path after .tjj deletion",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "protected.txt").as_deref() == Some("base\n"),
    );

    write_file(&repo_root, "protected.txt", "second unauthorized after delete\n");
    wait_until(
        "watcher to keep restoring after .tjj deletion",
        Duration::from_secs(5),
        || try_read_file(&repo_root, "protected.txt").as_deref() == Some("base\n"),
    );
}
