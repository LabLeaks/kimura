#![allow(dead_code)]

/**
@module KIMURA.TESTS.SUPPORT.EXEC
Shared integration-test process harness for running kimura commands and asserting CLI outcomes.
*/
// @fileimplements KIMURA.TESTS.SUPPORT.EXEC
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value as JsonValue;
use sha2::{Digest, Sha256};

static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

pub fn binary_path() -> PathBuf {
    std::env::var_os("CARGO_BIN_EXE_kimura")
        .or_else(|| std::env::var_os("CARGO_BIN_EXE_kimura_cli"))
        .map(PathBuf::from)
        .expect("cargo test should provide the built CLI binary path")
}

pub fn unique_temp_dir(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos();
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    path.push(format!("kimura-{name}-{nanos}-{counter}"));
    fs::create_dir_all(&path).expect("failed to create temp test directory");
    path
}

pub fn combined_output(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    format!("{stdout}{stderr}")
}

pub fn run_cli(repo_root: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(binary_path());
    command.current_dir(repo_root).args(args);
    apply_test_session_env(&mut command, repo_root);
    command
        .output()
        .unwrap_or_else(|err| panic!("failed to run kimura {:?}: {err}", args))
}

pub fn run_cli_with_env(repo_root: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new(binary_path());
    command.current_dir(repo_root).args(args);
    apply_test_session_env(&mut command, repo_root);
    for (key, value) in envs {
        command.env(key, value);
    }
    command
        .output()
        .unwrap_or_else(|err| panic!("failed to run kimura {:?} with env: {err}", args))
}

pub fn run_cli_with_owned_env(
    repo_root: &Path,
    args: &[&str],
    envs: &[(String, String)],
) -> Output {
    let mut command = Command::new(binary_path());
    command.current_dir(repo_root).args(args);
    apply_test_session_env(&mut command, repo_root);
    for (key, value) in envs {
        command.env(key, value);
    }
    command
        .output()
        .unwrap_or_else(|err| panic!("failed to run kimura {:?} with owned env: {err}", args))
}

pub fn run_cli_with_input(repo_root: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut command = Command::new(binary_path());
    command.current_dir(repo_root).args(args);
    apply_test_session_env(&mut command, repo_root);
    command.stdin(Stdio::piped());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .unwrap_or_else(|err| panic!("failed to run kimura {:?} with stdin: {err}", args));
    {
        let mut stdin = child.stdin.take().expect("stdin should be piped");
        stdin
            .write_all(input)
            .unwrap_or_else(|err| panic!("failed to write stdin for kimura {:?}: {err}", args));
    }
    child
        .wait_with_output()
        .unwrap_or_else(|err| panic!("failed to collect kimura {:?} output: {err}", args))
}

pub fn run_cli_in_with_input(cwd: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut command = Command::new(binary_path());
    command.current_dir(cwd).args(args);
    apply_test_session_env(&mut command, cwd);
    command.stdin(Stdio::piped());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let mut child = command.spawn().unwrap_or_else(|err| {
        panic!(
            "failed to run kimura {:?} in {} with stdin: {err}",
            args,
            cwd.display()
        )
    });
    {
        let mut stdin = child.stdin.take().expect("stdin should be piped");
        stdin.write_all(input).unwrap_or_else(|err| {
            panic!(
                "failed to write stdin for kimura {:?} in {}: {err}",
                args,
                cwd.display()
            )
        });
    }
    child.wait_with_output().unwrap_or_else(|err| {
        panic!(
            "failed to collect kimura {:?} output in {}: {err}",
            args,
            cwd.display()
        )
    })
}

pub fn run_cli_in(cwd: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(binary_path());
    command.current_dir(cwd).args(args);
    apply_test_session_env(&mut command, cwd);
    command.output().unwrap_or_else(|err| {
        panic!(
            "failed to run kimura {:?} in {}: {err}",
            args,
            cwd.display()
        )
    })
}

pub fn run_cli_in_with_owned_env(cwd: &Path, args: &[&str], envs: &[(String, String)]) -> Output {
    let mut command = Command::new(binary_path());
    command.current_dir(cwd).args(args);
    apply_test_session_env(&mut command, cwd);
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().unwrap_or_else(|err| {
        panic!(
            "failed to run kimura {:?} in {} with env: {err}",
            args,
            cwd.display()
        )
    })
}

pub fn run_ok(repo_root: &Path, args: &[&str]) -> String {
    let output = run_cli(repo_root, args);
    if !output.status.success() {
        panic!(
            "command failed: kimura {:?}\n{}",
            args,
            combined_output(&output)
        );
    }
    combined_output(&output)
}

pub fn run_cli_as_active_workspace(repo_root: &Path, args: &[&str]) -> Output {
    run_cli_with_owned_env(repo_root, args, &active_workspace_command_env(repo_root))
}

pub fn run_ok_as_active_workspace(repo_root: &Path, args: &[&str]) -> String {
    let output = run_cli_as_active_workspace(repo_root, args);
    if !output.status.success() {
        panic!(
            "command failed: kimura {:?} with active workspace env\n{}",
            args,
            combined_output(&output)
        );
    }
    combined_output(&output)
}

pub fn run_err_as_active_workspace(repo_root: &Path, args: &[&str]) -> String {
    let output = run_cli_as_active_workspace(repo_root, args);
    if output.status.success() {
        panic!(
            "command unexpectedly succeeded: kimura {:?} with active workspace env",
            args
        );
    }
    combined_output(&output)
}

pub fn run_ok_with_env(repo_root: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let output = run_cli_with_env(repo_root, args, envs);
    if !output.status.success() {
        panic!(
            "command failed: kimura {:?}\n{}",
            args,
            combined_output(&output)
        );
    }
    output
}

pub fn run_ok_with_owned_env(repo_root: &Path, args: &[&str], envs: &[(String, String)]) -> Output {
    let output = run_cli_with_owned_env(repo_root, args, envs);
    if !output.status.success() {
        panic!(
            "command failed: kimura {:?}\n{}",
            args,
            combined_output(&output)
        );
    }
    output
}

pub fn run_ok_in(cwd: &Path, args: &[&str]) -> String {
    let output = run_cli_in(cwd, args);
    if !output.status.success() {
        panic!(
            "command failed: kimura {:?} in {}\n{}",
            args,
            cwd.display(),
            combined_output(&output)
        );
    }
    combined_output(&output)
}

pub fn run_ok_in_active_workspace(repo_root: &Path, args: &[&str]) -> String {
    let output = run_cli_in(&active_workspace_root(repo_root), args);
    if !output.status.success() {
        panic!(
            "command failed: kimura {:?} in active workspace for {}\n{}",
            args,
            repo_root.display(),
            combined_output(&output)
        );
    }
    combined_output(&output)
}

pub fn run_ok_in_with_owned_env(cwd: &Path, args: &[&str], envs: &[(String, String)]) -> String {
    let output = run_cli_in_with_owned_env(cwd, args, envs);
    if !output.status.success() {
        panic!(
            "command failed: kimura {:?} in {} with env\n{}",
            args,
            cwd.display(),
            combined_output(&output)
        );
    }
    combined_output(&output)
}

pub fn run_err_in_active_workspace(repo_root: &Path, args: &[&str]) -> String {
    let cwd = active_workspace_root(repo_root);
    let output = run_cli_in(&cwd, args);
    if output.status.success() {
        panic!(
            "command unexpectedly succeeded: kimura {:?} in active workspace for {}",
            args,
            repo_root.display()
        );
    }
    combined_output(&output)
}

pub fn run_err_in_with_owned_env(cwd: &Path, args: &[&str], envs: &[(String, String)]) -> String {
    let output = run_cli_in_with_owned_env(cwd, args, envs);
    if output.status.success() {
        panic!(
            "command unexpectedly succeeded: kimura {:?} in {} with env",
            args,
            cwd.display()
        );
    }
    combined_output(&output)
}

pub fn run_err(repo_root: &Path, args: &[&str]) -> String {
    let output = run_cli(repo_root, args);
    if output.status.success() {
        panic!("command unexpectedly succeeded: kimura {:?}", args);
    }
    combined_output(&output)
}

pub fn run_ok_with_input(repo_root: &Path, args: &[&str], input: &[u8]) -> String {
    let output = run_cli_with_input(repo_root, args, input);
    if !output.status.success() {
        panic!(
            "command failed: kimura {:?}\n{}",
            args,
            combined_output(&output)
        );
    }
    combined_output(&output)
}

pub fn run_err_with_input(repo_root: &Path, args: &[&str], input: &[u8]) -> String {
    let output = run_cli_with_input(repo_root, args, input);
    if output.status.success() {
        panic!("command unexpectedly succeeded: kimura {:?}", args);
    }
    combined_output(&output)
}

pub fn run_err_in_with_input(cwd: &Path, args: &[&str], input: &[u8]) -> String {
    let output = run_cli_in_with_input(cwd, args, input);
    if output.status.success() {
        panic!(
            "command unexpectedly succeeded: kimura {:?} in {}",
            args,
            cwd.display()
        );
    }
    combined_output(&output)
}

pub fn run_err_in(cwd: &Path, args: &[&str]) -> String {
    let output = run_cli_in(cwd, args);
    if output.status.success() {
        panic!(
            "command unexpectedly succeeded: kimura {:?} in {}",
            args,
            cwd.display()
        );
    }
    combined_output(&output)
}

pub fn run_bash_in(cwd: &Path, script: &str) -> Output {
    let repo_root = repo_root_for_test_cwd(cwd);
    Command::new("bash")
        .current_dir(cwd)
        .arg("-lc")
        .arg(script)
        .env("XDG_STATE_HOME", signoff_state_home(&repo_root))
        .output()
        .unwrap_or_else(|err| panic!("failed to run bash in {}: {err}", cwd.display()))
}

pub fn run_bash_ok_in(cwd: &Path, script: &str) -> String {
    let output = run_bash_in(cwd, script);
    if !output.status.success() {
        panic!(
            "bash script failed in {}\nscript:\n{}\n{}",
            cwd.display(),
            script,
            combined_output(&output)
        );
    }
    combined_output(&output)
}

pub fn run_kimura_shell_session(repo_root: &Path, commands: &[&str]) -> Output {
    let binary = binary_path();
    let mut script = format!("set -e\neval \"$({} shell init bash)\"\n", binary.display());
    for command in commands {
        script.push_str(command);
        script.push('\n');
    }
    run_bash_in(repo_root, &script)
}

pub fn run_err_with_owned_env(
    repo_root: &Path,
    args: &[&str],
    envs: &[(String, String)],
) -> String {
    let output = run_cli_with_owned_env(repo_root, args, envs);
    if output.status.success() {
        panic!("command unexpectedly succeeded: kimura {:?}", args);
    }
    combined_output(&output)
}

pub fn write_file(repo_root: &Path, path: &str, contents: &str) {
    fs::write(repo_root.join(path), contents).expect("failed to write test file");
}

pub fn read_file(repo_root: &Path, path: &str) -> String {
    fs::read_to_string(repo_root.join(path)).expect("failed to read test file")
}

pub fn try_read_file(repo_root: &Path, path: &str) -> Option<String> {
    fs::read_to_string(repo_root.join(path)).ok()
}

pub fn run_jj(repo_root: &Path, args: &[&str]) -> Output {
    Command::new("jj")
        .current_dir(repo_root)
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("failed to run jj {:?}: {err}", args))
}

pub fn run_jj_ok(repo_root: &Path, args: &[&str]) -> String {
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

pub fn run_jj_ok_in(cwd: &Path, args: &[&str]) -> String {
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

pub fn run_git(repo_root: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .current_dir(repo_root)
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("failed to run git {:?}: {err}", args))
}

pub fn run_git_ok(repo_root: &Path, args: &[&str]) -> String {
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

pub fn signoff_state_home(repo_root: &Path) -> PathBuf {
    repo_root.join(".tmp").join("xdg-state")
}

pub fn repo_root_for_test_cwd(cwd: &Path) -> PathBuf {
    for candidate in cwd.ancestors() {
        if candidate.join(".kimura.toml").exists() {
            return candidate.to_path_buf();
        }
    }
    let output = Command::new("jj")
        .current_dir(cwd)
        .args([
            "workspace",
            "list",
            "-T",
            "name ++ \"\\t\" ++ root ++ \"\\n\"",
        ])
        .output();
    if let Ok(output) = output {
        if output.status.success() {
            let listed = String::from_utf8_lossy(&output.stdout);
            let mut fallback = None;
            for line in listed.lines() {
                let Some((name, root)) = line.split_once('\t') else {
                    continue;
                };
                let candidate = PathBuf::from(root.trim());
                if !candidate.join(".kimura.toml").exists() {
                    continue;
                }
                if name.trim() == "default" {
                    return candidate;
                }
                if fallback.is_none() {
                    fallback = Some(candidate);
                }
            }
            if let Some(candidate) = fallback {
                return candidate;
            }
        }
    }
    cwd.to_path_buf()
}

pub fn session_credentials_dir(repo_root: &Path) -> PathBuf {
    signoff_state_home(repo_root)
        .join("kimura")
        .join("task-workspace-sessions")
}

pub fn current_session_dir(repo_root: &Path) -> PathBuf {
    signoff_state_home(repo_root)
        .join("kimura")
        .join("task-workspace-current")
}

pub fn active_task_workspace_lease_path(repo_root: &Path) -> PathBuf {
    let key = hex::encode(Sha256::digest(normalized_path_string(repo_root).as_bytes()));
    signoff_state_home(repo_root)
        .join("kimura")
        .join("task-workspace-active")
        .join(format!("{key}.json"))
}

pub fn signoff_secret_path(repo_root: &Path) -> PathBuf {
    signoff_state_home(repo_root)
        .join("kimura")
        .join("signoff-secret")
}

pub fn recovery_key_path(repo_root: &Path) -> PathBuf {
    signoff_state_home(repo_root)
        .join("kimura")
        .join("recovery-key")
}

pub fn normalized_path_string(path: &Path) -> String {
    fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

pub fn session_credential_for_workspace(cwd: &Path) -> Option<PathBuf> {
    let repo_root = repo_root_for_test_cwd(cwd);
    let sessions_dir = session_credentials_dir(&repo_root);
    let mut best: Option<(String, PathBuf)> = None;
    let cwd_string = normalized_path_string(cwd);
    let entries = fs::read_dir(&sessions_dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        let Some(raw) = fs::read_to_string(&path).ok() else {
            continue;
        };
        let Some(value) = serde_json::from_str::<JsonValue>(&raw).ok() else {
            continue;
        };
        let Some(workspace_root) = value.get("workspace_root").and_then(JsonValue::as_str) else {
            continue;
        };
        let matches_workspace_root =
            normalized_path_string(Path::new(workspace_root)) == cwd_string;
        if !matches_workspace_root {
            continue;
        }
        let issued_at = value
            .get("issued_at")
            .and_then(JsonValue::as_str)
            .unwrap_or_default()
            .to_string();
        match &best {
            Some((current, _)) if current >= &issued_at => {}
            _ => best = Some((issued_at, path)),
        }
    }

    best.map(|(_, path)| path).or_else(|| {
        if normalized_path_string(cwd) == normalized_path_string(&repo_root) {
            session_credential_for_active_workspace(&repo_root)
        } else {
            None
        }
    })
}

fn active_workspace_binding(repo_root: &Path) -> Option<(String, String)> {
    let path = active_task_workspace_lease_path(repo_root);
    let raw = fs::read_to_string(path).ok()?;
    let value = serde_json::from_str::<JsonValue>(&raw).ok()?;
    let workspace = value.get("workspace")?.as_str()?.to_string();
    let workspace_root = value.get("workspace_root")?.as_str()?.to_string();
    Some((workspace, workspace_root))
}

pub fn active_workspace_root(repo_root: &Path) -> PathBuf {
    let (_, workspace_root) = active_workspace_binding(repo_root).unwrap_or_else(|| {
        panic!(
            "missing active workspace binding for {}",
            repo_root.display()
        )
    });
    PathBuf::from(workspace_root)
}

fn active_workspace_command_env(repo_root: &Path) -> Vec<(String, String)> {
    let (workspace, _) = active_workspace_binding(repo_root).unwrap_or_else(|| {
        panic!(
            "missing active workspace binding for {}",
            repo_root.display()
        )
    });
    vec![
        (
            "XDG_STATE_HOME".to_string(),
            signoff_state_home(repo_root).display().to_string(),
        ),
        ("KIMURA_WORKSPACE_NAME".to_string(), workspace),
    ]
}

fn session_credential_for_active_workspace(repo_root: &Path) -> Option<PathBuf> {
    let (active_workspace, active_workspace_root) = active_workspace_binding(repo_root)?;
    let sessions_dir = session_credentials_dir(repo_root);
    let mut best: Option<(String, PathBuf)> = None;

    for entry in fs::read_dir(&sessions_dir).ok()?.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        let Some(raw) = fs::read_to_string(&path).ok() else {
            continue;
        };
        let Some(value) = serde_json::from_str::<JsonValue>(&raw).ok() else {
            continue;
        };
        let matches = value
            .get("workspace")
            .and_then(JsonValue::as_str)
            .map(|workspace| workspace == active_workspace)
            .unwrap_or(false)
            && value
                .get("workspace_root")
                .and_then(JsonValue::as_str)
                .map(|root| normalized_path_string(Path::new(root)) == active_workspace_root)
                .unwrap_or(false);
        if !matches {
            continue;
        }
        let issued_at = value
            .get("issued_at")
            .and_then(JsonValue::as_str)
            .unwrap_or_default()
            .to_string();
        match &best {
            Some((current, _)) if current >= &issued_at => {}
            _ => best = Some((issued_at, path)),
        }
    }

    best.map(|(_, path)| path)
}

pub fn apply_test_session_env(command: &mut Command, cwd: &Path) {
    let repo_root = repo_root_for_test_cwd(cwd);
    command.env("XDG_STATE_HOME", signoff_state_home(&repo_root));
    let credential_path = if normalized_path_string(cwd) == normalized_path_string(&repo_root) {
        None
    } else {
        session_credential_for_workspace(cwd)
    };
    if let Some(path) = credential_path {
        command.env("KIMURA_SESSION_CREDENTIAL_PATH", path);
    }
}

pub fn signoff_env(repo_root: &Path) -> Vec<(String, String)> {
    vec![(
        "XDG_STATE_HOME".to_string(),
        signoff_state_home(repo_root).display().to_string(),
    )]
}

pub fn write_secret(repo_root: &Path, contents: &str) {
    let path = signoff_state_home(repo_root)
        .join("kimura")
        .join("signoff-secret");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("failed to create audit secret directory");
    }
    fs::write(&path, contents)
        .unwrap_or_else(|err| panic!("failed to write audit secret {}: {err}", path.display()));
}

pub fn write_executable_script(path: &Path, contents: &str) {
    fs::write(path, contents)
        .unwrap_or_else(|err| panic!("failed to write script {}: {err}", path.display()));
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
