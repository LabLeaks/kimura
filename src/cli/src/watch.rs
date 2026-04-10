use std::env;
use std::fs;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use chrono::{DateTime, Duration as ChronoDuration, Utc};

use crate::config::{normalize_scope, update_protected_scopes};
use crate::error::{CommandError, Result, TjjError, UsageError};
use crate::lease::{inspect_lease, load_lease_state, writes_are_authorized};
use crate::model::{
    TjjConfig, WatchRuntimeState, WatchStartResult, WatchStatusResult, WatchStopResult,
};
use crate::workspace::{current_workspace_name, read_workspace_task_id, workspace_state_path};

const CHANGE_PREFIXES: [&str; 6] = ["A ", "M ", "D ", "R ", "C ", "? "];

#[cfg(unix)]
unsafe extern "C" {
    fn setsid() -> i32;
}

#[derive(Debug, Clone)]
pub struct WatchRunOptions {
    pub workspace_name: String,
    pub poll_interval_ms: u64,
    pub session_additions: Vec<String>,
    pub session_ignores: Vec<String>,
}

fn watch_runtime_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".tjj").join("runtime").join("watch")
}

fn watch_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    watch_runtime_dir(repo_root).join(format!("{workspace_name}.toml"))
}

fn watch_stop_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    watch_runtime_dir(repo_root).join(format!("{workspace_name}.stop"))
}

fn ensure_watch_runtime_dir(repo_root: &Path) -> Result<()> {
    let path = watch_runtime_dir(repo_root);
    fs::create_dir_all(&path).map_err(|source| TjjError::Io {
        context: format!("creating {}", path.display()),
        source,
    })
}

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

fn load_runtime_state(path: &Path) -> Result<Option<WatchRuntimeState>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path).map_err(|source| TjjError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let state = toml::from_str(&raw).map_err(|source| TjjError::TomlParse {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(Some(state))
}

fn write_runtime_state(path: &Path, state: &WatchRuntimeState) -> Result<()> {
    let rendered = toml::to_string(state).map_err(|source| TjjError::TomlSerialize {
        context: format!("watch state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| TjjError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

fn remove_file_if_exists(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| TjjError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

fn run_command_in_dir(repo_root: &Path, program: &str, args: &[&str]) -> Result<String> {
    let rendered_command = std::iter::once(program)
        .chain(args.iter().copied())
        .collect::<Vec<_>>()
        .join(" ");
    let output = Command::new(program)
        .current_dir(repo_root)
        .args(args)
        .output()
        .map_err(|source| CommandError::Spawn {
            program: rendered_command.clone(),
            source,
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(CommandError::Failed {
            program: rendered_command,
            stderr: if stderr.is_empty() {
                format!(" (exit {})", output.status)
            } else {
                format!(": {stderr}")
            },
        }
        .into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn heartbeat_is_fresh(state: &WatchRuntimeState) -> bool {
    let Ok(heartbeat_at) = DateTime::parse_from_rfc3339(&state.heartbeat_at) else {
        return false;
    };
    let heartbeat_at = heartbeat_at.with_timezone(&Utc);
    let freshness_window_ms = state.poll_interval_ms.saturating_mul(4).max(2_000);
    heartbeat_at + ChronoDuration::milliseconds(freshness_window_ms as i64) > Utc::now()
}

fn normalize_scope_entry(value: &str) -> String {
    let mut normalized = value.trim().replace('\\', "/");
    while normalized.starts_with("./") {
        normalized = normalized[2..].to_string();
    }
    normalized
}

fn path_matches_scope(path: &str, scope: &str) -> bool {
    if scope.is_empty() {
        return true;
    }
    if scope.ends_with('/') {
        return path.starts_with(scope);
    }
    path == scope || path.starts_with(&format!("{scope}/"))
}

fn effective_protected_paths(config: &TjjConfig, state: &WatchRuntimeState) -> Vec<String> {
    let mut effective = config.protected_paths.clone();
    for scope in &state.session_additions {
        if !effective.iter().any(|existing| existing == scope) {
            effective.push(scope.clone());
        }
    }
    effective
}

fn effective_ignored_paths(config: &TjjConfig, state: &WatchRuntimeState) -> Vec<String> {
    let mut effective = config.ignored_paths.clone();
    for scope in &state.session_ignores {
        if !effective.iter().any(|existing| existing == scope) {
            effective.push(scope.clone());
        }
    }
    effective
}

fn path_is_protected(path: &str, protected_paths: &[String]) -> bool {
    if protected_paths.is_empty() {
        return false;
    }
    protected_paths
        .iter()
        .any(|scope| path_matches_scope(path, scope))
}

fn parse_changed_paths(repo_root: &Path) -> Result<Vec<String>> {
    let output = run_command_in_dir(repo_root, "jj", &["status"])?;
    let mut changed_paths = Vec::new();
    for raw_line in output.lines() {
        let line = raw_line.trim_end();
        if !CHANGE_PREFIXES
            .iter()
            .any(|prefix| line.starts_with(prefix))
        {
            continue;
        }
        let path = normalize_scope_entry(line[2..].trim());
        if !path.is_empty() {
            changed_paths.push(path);
        }
    }
    Ok(changed_paths)
}

fn protected_changed_paths(
    repo_root: &Path,
    config: &TjjConfig,
    state: &WatchRuntimeState,
) -> Result<Vec<String>> {
    let changed_paths = parse_changed_paths(repo_root)?;
    let protected_paths = effective_protected_paths(config, state);
    let ignored_paths = effective_ignored_paths(config, state);
    Ok(changed_paths
        .into_iter()
        .filter(|path| {
            !ignored_paths
                .iter()
                .any(|scope| path_matches_scope(path, scope))
                && path_is_protected(path, &protected_paths)
        })
        .collect())
}

fn restore_paths(repo_root: &Path, paths: &[String]) -> Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut args = vec!["restore"];
    args.extend(paths.iter().map(String::as_str));
    run_command_in_dir(repo_root, "jj", &args).map(|_| ())
}

fn inspect_watch(repo_root: &Path, workspace_name: &str) -> Result<WatchStatusResult> {
    let state_path = watch_state_path(repo_root, workspace_name);
    let stop_path = watch_stop_path(repo_root, workspace_name);
    let state = load_runtime_state(&state_path)?;
    let running = state.as_ref().map(heartbeat_is_fresh).unwrap_or(false);

    Ok(WatchStatusResult {
        workspace: workspace_name.to_string(),
        state_path,
        stop_path: stop_path.clone(),
        running,
        stop_requested: stop_path.exists(),
        lease_status: inspect_lease(repo_root, workspace_name)?,
        state,
    })
}

fn cleanup_stale_watch(repo_root: &Path, workspace_name: &str) -> Result<()> {
    remove_file_if_exists(&watch_state_path(repo_root, workspace_name))?;
    remove_file_if_exists(&watch_stop_path(repo_root, workspace_name))
}

pub fn start_watch(
    repo_root: &Path,
    config: &TjjConfig,
    args: &[String],
) -> Result<WatchStartResult> {
    let workspace_name = current_workspace_name();
    let mut poll_interval_ms = config.default_watch_poll_ms;
    let mut session_additions = Vec::new();
    let mut session_ignores = Vec::new();

    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--poll-ms" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue { flag: "--poll-ms" }.into());
                };
                poll_interval_ms = value
                    .parse::<u64>()
                    .ok()
                    .filter(|value| *value > 0)
                    .ok_or_else(|| UsageError::InvalidWatchFlag {
                        flag: format!("--poll-ms {}", value),
                    })?;
                idx += 2;
            }
            "--add" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue { flag: "--add" }.into());
                };
                let scope = normalize_scope(value);
                if !scope.is_empty() {
                    session_additions.push(scope);
                }
                idx += 2;
            }
            "--ignore" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue { flag: "--ignore" }.into());
                };
                let scope = normalize_scope(value);
                if !scope.is_empty() {
                    session_ignores.push(scope);
                }
                idx += 2;
            }
            other => {
                return Err(UsageError::InvalidWatchFlag {
                    flag: other.to_string(),
                }
                .into())
            }
        }
    }

    ensure_watch_runtime_dir(repo_root)?;
    let existing = inspect_watch(repo_root, &workspace_name)?;
    if existing.running {
        return Ok(WatchStartResult {
            already_running: true,
            status: existing,
        });
    }
    cleanup_stale_watch(repo_root, &workspace_name)?;

    let exe = env::current_exe().map_err(|source| TjjError::Io {
        context: "resolving current executable".to_string(),
        source,
    })?;
    let mut command = Command::new(exe);
    command
        .current_dir(repo_root)
        .args([
            "watch",
            "run",
            "--workspace",
            &workspace_name,
            "--poll-ms",
            &poll_interval_ms.to_string(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    for scope in &session_additions {
        command.args(["--add", scope]);
    }
    for scope in &session_ignores {
        command.args(["--ignore", scope]);
    }
    #[cfg(unix)]
    unsafe {
        command.pre_exec(|| {
            if setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    command.spawn().map_err(|source| CommandError::Spawn {
        program: "tjj watch run".to_string(),
        source,
    })?;

    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let status = inspect_watch(repo_root, &workspace_name)?;
        if status.running {
            return Ok(WatchStartResult {
                already_running: false,
                status,
            });
        }
        if Instant::now() >= deadline {
            return Err(CommandError::Failed {
                program: "tjj watch start".to_string(),
                stderr: ": watcher did not become ready".to_string(),
            }
            .into());
        }
        thread::sleep(Duration::from_millis(100));
    }
}

pub fn watch_status(repo_root: &Path) -> Result<WatchStatusResult> {
    let workspace_name = current_workspace_name();
    inspect_watch(repo_root, &workspace_name)
}

pub fn stop_watch(repo_root: &Path) -> Result<WatchStopResult> {
    let workspace_name = current_workspace_name();
    ensure_watch_runtime_dir(repo_root)?;

    let status = inspect_watch(repo_root, &workspace_name)?;
    if !status.running {
        cleanup_stale_watch(repo_root, &workspace_name)?;
        return Ok(WatchStopResult {
            stopped: false,
            status: inspect_watch(repo_root, &workspace_name)?,
        });
    }

    fs::write(
        &status.stop_path,
        format!("requested_at = \"{}\"\n", now_rfc3339()),
    )
    .map_err(|source| TjjError::Io {
        context: format!("writing {}", status.stop_path.display()),
        source,
    })?;

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let status = inspect_watch(repo_root, &workspace_name)?;
        if !status.running && !status.state_path.exists() {
            return Ok(WatchStopResult {
                stopped: true,
                status,
            });
        }
        if Instant::now() >= deadline {
            return Ok(WatchStopResult {
                stopped: false,
                status,
            });
        }
        thread::sleep(Duration::from_millis(100));
    }
}

pub fn run_watch_loop(
    repo_root: &Path,
    config: &TjjConfig,
    options: &WatchRunOptions,
) -> Result<()> {
    ensure_watch_runtime_dir(repo_root)?;
    let state_path = watch_state_path(repo_root, &options.workspace_name);
    let stop_path = watch_stop_path(repo_root, &options.workspace_name);
    remove_file_if_exists(&stop_path)?;

    let mut state = WatchRuntimeState {
        workspace: options.workspace_name.clone(),
        pid: std::process::id(),
        repo_root: repo_root.display().to_string(),
        poll_interval_ms: options.poll_interval_ms,
        started_at: now_rfc3339(),
        heartbeat_at: now_rfc3339(),
        session_additions: options.session_additions.clone(),
        session_ignores: options.session_ignores.clone(),
        last_restore_at: String::new(),
        last_restore_paths: Vec::new(),
    };
    write_runtime_state(&state_path, &state)?;

    loop {
        if stop_path.exists() {
            break;
        }

        let active_task_id =
            read_workspace_task_id(&workspace_state_path(repo_root, &options.workspace_name));
        let lease = load_lease_state(&crate::lease::lease_state_path(
            repo_root,
            &options.workspace_name,
        ))?;
        if !writes_are_authorized(lease.as_ref(), &active_task_id) {
            let paths = protected_changed_paths(repo_root, config, &state)?;
            if !paths.is_empty() {
                restore_paths(repo_root, &paths)?;
                state.last_restore_at = now_rfc3339();
                state.last_restore_paths = paths;
            }
        }

        state.heartbeat_at = now_rfc3339();
        write_runtime_state(&state_path, &state)?;
        thread::sleep(Duration::from_millis(options.poll_interval_ms));
    }

    remove_file_if_exists(&state_path)?;
    remove_file_if_exists(&stop_path)?;
    Ok(())
}

pub fn parse_watch_run_args(args: &[String], default_poll_ms: u64) -> Result<WatchRunOptions> {
    let mut workspace_name = String::new();
    let mut poll_interval_ms = default_poll_ms;
    let mut session_additions = Vec::new();
    let mut session_ignores = Vec::new();
    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--workspace" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue {
                        flag: "--workspace",
                    }
                    .into());
                };
                workspace_name = value.clone();
                idx += 2;
            }
            "--add" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue { flag: "--add" }.into());
                };
                let scope = normalize_scope(value);
                if !scope.is_empty() {
                    session_additions.push(scope);
                }
                idx += 2;
            }
            "--ignore" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue { flag: "--ignore" }.into());
                };
                let scope = normalize_scope(value);
                if !scope.is_empty() {
                    session_ignores.push(scope);
                }
                idx += 2;
            }
            "--poll-ms" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue { flag: "--poll-ms" }.into());
                };
                poll_interval_ms = value
                    .parse::<u64>()
                    .ok()
                    .filter(|candidate| *candidate > 0)
                    .ok_or_else(|| UsageError::InvalidWatchFlag {
                        flag: format!("--poll-ms {}", value),
                    })?;
                idx += 2;
            }
            other => {
                return Err(UsageError::InvalidWatchFlag {
                    flag: other.to_string(),
                }
                .into())
            }
        }
    }

    if workspace_name.trim().is_empty() {
        return Err(UsageError::WatchRunRequiresWorkspace.into());
    }
    Ok(WatchRunOptions {
        workspace_name,
        poll_interval_ms,
        session_additions,
        session_ignores,
    })
}

pub fn add_watch_scopes(repo_root: &Path, args: &[String]) -> Result<Vec<String>> {
    if args.is_empty() {
        return Err(UsageError::WatchRequiresMatcher {
            command: "watch add",
        }
        .into());
    }
    let requested = args
        .iter()
        .map(|value| normalize_scope(value))
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    if requested.is_empty() {
        return Err(UsageError::WatchRequiresMatcher {
            command: "watch add",
        }
        .into());
    }
    update_protected_scopes(repo_root, |protected_paths| {
        for scope in &requested {
            if !protected_paths.iter().any(|existing| existing == scope) {
                protected_paths.push(scope.clone());
            }
        }
    })
}

pub fn remove_watch_scopes(repo_root: &Path, args: &[String]) -> Result<Vec<String>> {
    if args.is_empty() {
        return Err(UsageError::WatchRequiresMatcher {
            command: "watch remove",
        }
        .into());
    }
    let requested = args
        .iter()
        .map(|value| normalize_scope(value))
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    if requested.is_empty() {
        return Err(UsageError::WatchRequiresMatcher {
            command: "watch remove",
        }
        .into());
    }
    update_protected_scopes(repo_root, |protected_paths| {
        protected_paths.retain(|existing| !requested.iter().any(|scope| scope == existing));
    })
}
