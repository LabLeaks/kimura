#![allow(dead_code)]

/**
@module KIMURA.TESTS.SUPPORT.WORKSPACE
Shared integration-test helpers for managed workspace inspection and controlled runtime fixture setup when integration scenarios cannot yet be bootstrapped purely through public CLI flows.
*/
// @fileimplements KIMURA.TESTS.SUPPORT.WORKSPACE
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use kimura::test_support::read_archived_task_toml;
use toml::Value;

use crate::common::{
    active_task_workspace_lease_path, combined_output, run_cli_as_active_workspace,
    run_cli_with_owned_env, run_jj, run_jj_ok, run_jj_ok_in, signoff_state_home,
};
use serde_json::Value as JsonValue;

pub fn write_workspace_task_id(repo_root: &Path, workspace_name: &str, task_id: &str) {
    let path = repo_root
        .join(".kimura")
        .join("workspaces")
        .join(format!("{workspace_name}.toml"));
    fs::write(&path, format!("task_id = \"{task_id}\"\n"))
        .unwrap_or_else(|err| panic!("failed to write workspace state {}: {err}", path.display()));
}

pub fn read_workspace_task_id_from_path(path: &Path) -> String {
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

pub fn workspace_paused(repo_root: &Path, workspace_name: &str) -> bool {
    let path = workspace_state_path(repo_root, workspace_name);
    let raw = fs::read_to_string(&path).unwrap_or_default();
    raw.parse::<Value>()
        .ok()
        .and_then(|value| value.get("paused").and_then(Value::as_bool))
        .unwrap_or(false)
}

#[cfg(unix)]
pub fn workspace_mode(path: &Path) -> u32 {
    fs::metadata(path)
        .unwrap_or_else(|err| panic!("failed to stat workspace {}: {err}", path.display()))
        .permissions()
        .mode()
        & 0o777
}

pub fn archived_task_path(repo_root: &Path, task_id: &str) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("tasks")
        .join("archive")
        .join(format!("{task_id}.toml"))
}

pub fn archived_task_file(repo_root: &Path, task_id: &str) -> Value {
    read_archived_task_toml(repo_root, task_id)
}

pub fn newest_rollup_record_path(repo_root: &Path) -> PathBuf {
    let rollups_dir = repo_root.join(".kimura").join("rollups");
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

pub fn rollup_record(repo_root: &Path) -> Value {
    let path = newest_rollup_record_path(repo_root);
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read rollup record {}: {err}", path.display()));
    raw.parse::<Value>()
        .unwrap_or_else(|err| panic!("failed to parse rollup record {}: {err}", path.display()))
}

pub fn watch_runtime_state(repo_root: &Path, workspace_name: &str) -> Value {
    let path = repo_root
        .join(".kimura")
        .join("runtime")
        .join("watch")
        .join(format!("{workspace_name}.toml"));
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read watch state {}: {err}", path.display()));
    raw.parse::<Value>()
        .unwrap_or_else(|err| panic!("failed to parse watch state {}: {err}", path.display()))
}

pub fn workspace_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("workspaces")
        .join(format!("{workspace_name}.toml"))
}

pub fn managed_workspace_root_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura-workspaces")
}

pub fn managed_workspace_path(repo_root: &Path, task_id: &str) -> PathBuf {
    managed_workspace_root_dir(repo_root).join(format!("task-{task_id}"))
}

pub fn jj_workspace_names(repo_root: &Path) -> Vec<String> {
    let output = run_jj(
        repo_root,
        &[
            "workspace",
            "list",
            "-T",
            "name ++ \"\\t\" ++ root ++ \"\\n\"",
        ],
    );
    assert!(
        output.status.success(),
        "jj workspace list failed: {}",
        combined_output(&output)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            line.split_once('\t')
                .map(|(name, _)| name.trim().to_string())
        })
        .collect()
}

pub fn local_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("runtime")
        .join("local")
        .join(format!("{workspace_name}.toml"))
}

pub fn execution_authorization_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("runtime")
        .join("execution-auth")
        .join(format!("{workspace_name}.toml"))
}

pub fn recovery_artifacts_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("runtime").join("recoveries")
}

pub fn write_execution_authorization_value(repo_root: &Path, workspace_name: &str, value: &Value) {
    let path = execution_authorization_path(repo_root, workspace_name);
    fs::write(&path, value.to_string()).unwrap_or_else(|err| {
        panic!(
            "failed to write execution authorization state {}: {err}",
            path.display()
        )
    });
}

pub fn current_jj_change_id(repo_root: &Path) -> String {
    let output = std::process::Command::new("jj")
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

pub fn current_jj_change_id_in(cwd: &Path) -> String {
    let output = std::process::Command::new("jj")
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

pub fn set_rollup_base(repo_root: &Path, base_revision: &str) {
    let path = repo_root.join(".kimura.toml");
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read config {}: {err}", path.display()));
    let updated = raw.replace(
        "rollup_base = \"main\"",
        &format!("rollup_base = \"{base_revision}\""),
    );
    fs::write(&path, updated)
        .unwrap_or_else(|err| panic!("failed to write config {}: {err}", path.display()));
}

pub fn revision_change_id(repo_root: &Path, revset: &str) -> String {
    let output = run_jj(
        repo_root,
        &["log", "-r", revset, "--no-graph", "-T", "change_id"],
    );
    assert!(
        output.status.success(),
        "jj log failed: {}",
        combined_output(&output)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

pub fn bind_task_to_managed_home(
    repo_root: &Path,
    task_id: &str,
) -> (PathBuf, Vec<(String, String)>) {
    let start_output = crate::common::run_ok(repo_root, &["task", "start", task_id]);
    let workspace_root = start_output
        .lines()
        .find_map(|line| line.strip_prefix("Workspace root: "))
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("missing workspace root in output:\n{start_output}"));
    let credential_path = start_output
        .lines()
        .find_map(|line| line.strip_prefix("Session credential path: "))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| panic!("missing session credential path in output:\n{start_output}"));
    let env = vec![
        (
            "XDG_STATE_HOME".to_string(),
            signoff_state_home(repo_root).display().to_string(),
        ),
        (
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            credential_path,
        ),
    ];
    (workspace_root, env)
}

pub fn bind_task_to_managed_home_from(
    repo_root: &Path,
    start_cwd: &Path,
    task_id: &str,
) -> (PathBuf, Vec<(String, String)>) {
    let start_output = crate::common::run_ok_in(start_cwd, &["task", "start", task_id]);
    let workspace_root = start_output
        .lines()
        .find_map(|line| line.strip_prefix("Workspace root: "))
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("missing workspace root in output:\n{start_output}"));
    let credential_path = start_output
        .lines()
        .find_map(|line| line.strip_prefix("Session credential path: "))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| panic!("missing session credential path in output:\n{start_output}"));
    let env = vec![
        (
            "XDG_STATE_HOME".to_string(),
            signoff_state_home(repo_root).display().to_string(),
        ),
        (
            "KIMURA_SESSION_CREDENTIAL_PATH".to_string(),
            credential_path,
        ),
    ];
    (workspace_root, env)
}

pub fn establish_jj_baseline(repo_root: &Path, tracked_paths: &[&str]) {
    let mut args = vec!["file", "track"];
    args.extend(tracked_paths.iter().copied());
    run_jj_ok(repo_root, &args);
    run_jj_ok(repo_root, &["describe", "-m", "test baseline"]);
    run_jj_ok(repo_root, &["new"]);
}

pub fn establish_jj_baseline_in(cwd: &Path, tracked_paths: &[&str]) {
    let mut args = vec!["file", "track"];
    args.extend(tracked_paths.iter().copied());
    run_jj_ok_in(cwd, &args);
    run_jj_ok_in(cwd, &["describe", "-m", "test baseline"]);
    run_jj_ok_in(cwd, &["new"]);
}

pub fn active_workspace_name(repo_root: &Path) -> String {
    let path = active_task_workspace_lease_path(repo_root);
    let raw = fs::read_to_string(&path).unwrap_or_default();
    serde_json::from_str::<JsonValue>(&raw)
        .ok()
        .and_then(|value| {
            value
                .get("workspace")
                .and_then(JsonValue::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| "default".to_string())
}

pub fn wait_until(description: &str, timeout: Duration, mut predicate: impl FnMut() -> bool) {
    let started = Instant::now();
    while started.elapsed() < timeout {
        if predicate() {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("timed out waiting for {description}");
}

pub fn remove_dir_all_eventually(path: &Path, description: &str) {
    wait_until(description, Duration::from_secs(5), || {
        if !path.exists() {
            return true;
        }
        fs::remove_dir_all(path).is_ok() || !path.exists()
    });
}

pub struct WatchGuard {
    repo_root: PathBuf,
    workspace_name: String,
    child: Child,
}

impl WatchGuard {
    pub fn start(repo_root: &Path, args: &[&str]) -> Self {
        let workspace_name = active_workspace_name(repo_root);
        Self::start_for_workspace(repo_root, &workspace_name, args)
    }

    pub fn start_for_workspace(repo_root: &Path, workspace_name: &str, args: &[&str]) -> Self {
        let mut command = Command::new(crate::common::binary_path());
        command
            .current_dir(repo_root)
            .arg("watch")
            .arg("run")
            .arg("--workspace")
            .arg(workspace_name)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .env("XDG_STATE_HOME", signoff_state_home(repo_root))
            .env("KIMURA_WORKSPACE_NAME", workspace_name);
        command.args(args);
        let child = command.spawn().unwrap_or_else(|err| {
            panic!(
                "failed to spawn watch run in {}: {err}",
                repo_root.display()
            )
        });
        let guard = Self {
            repo_root: repo_root.to_path_buf(),
            workspace_name: workspace_name.to_string(),
            child,
        };
        wait_until("watcher to report running", Duration::from_secs(5), || {
            guard.status().contains("Watcher running: yes")
        });
        guard
    }

    pub fn status(&self) -> String {
        combined_output(&run_cli_with_owned_env(
            &self.repo_root,
            &["watch", "status"],
            &[(
                "KIMURA_WORKSPACE_NAME".to_string(),
                self.workspace_name.clone(),
            )],
        ))
    }
}

impl Drop for WatchGuard {
    fn drop(&mut self) {
        let _ = run_cli_with_owned_env(
            &self.repo_root,
            &["watch", "stop"],
            &[(
                "KIMURA_WORKSPACE_NAME".to_string(),
                self.workspace_name.clone(),
            )],
        );
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => thread::sleep(Duration::from_millis(50)),
                Err(_) => break,
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
