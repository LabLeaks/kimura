use std::env;
use std::fs;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use chrono::{DateTime, Duration as ChronoDuration, Utc};

use crate::error::{CommandError, KimuraError, Result};
use crate::execution_auth::{
    execution_authorization_path, inspect_execution_authorization,
    load_execution_authorization, writes_are_authorized,
};
use crate::model::{
    KimuraConfig, WatchRuntimeState, WatchStartResult, WatchStatusResult, WatchStopResult,
};
use crate::wire::WatchRuntimeStateDto;
use crate::workspace::{
    current_workspace_name, read_workspace_task_id, workspace_root_for, workspace_state_path,
};

const CHANGE_PREFIXES: [&str; 6] = ["A ", "M ", "D ", "R ", "C ", "? "];

#[cfg(unix)]
unsafe extern "C" {
    fn setsid() -> i32;
}

#[derive(Debug, Clone)]
pub struct WatchStartOptions {
    pub poll_interval_ms: u64,
}

#[derive(Debug, Clone)]
pub struct WatchRunOptions {
    pub workspace_name: String,
    pub poll_interval_ms: u64,
}

fn watch_runtime_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("runtime").join("watch")
}

fn watch_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    watch_runtime_dir(repo_root).join(format!("{workspace_name}.toml"))
}

fn watch_stop_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    watch_runtime_dir(repo_root).join(format!("{workspace_name}.stop"))
}

fn ensure_watch_runtime_dir(repo_root: &Path) -> Result<()> {
    let path = watch_runtime_dir(repo_root);
    fs::create_dir_all(&path).map_err(|source| KimuraError::Io {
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
    let raw = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let state =
        toml::from_str::<WatchRuntimeStateDto>(&raw).map_err(|source| KimuraError::TomlParse {
            path: path.to_path_buf(),
            source,
        })?;
    Ok(Some(state.into()))
}

fn write_runtime_state(path: &Path, state: &WatchRuntimeState) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    let dto = WatchRuntimeStateDto::from(state);
    let rendered = toml::to_string(&dto).map_err(|source| KimuraError::TomlSerialize {
        context: format!("watch state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

fn remove_file_if_exists(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| KimuraError::Io {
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

fn normalize_changed_path(value: &str) -> String {
    let mut normalized = value.trim().replace('\\', "/");
    while normalized.starts_with("./") {
        normalized = normalized[2..].to_string();
    }
    normalized
}

fn parse_changed_paths(workspace_root: &Path) -> Result<Vec<String>> {
    let output = run_command_in_dir(workspace_root, "jj", &["status"])?;
    let mut changed_paths = Vec::new();
    for raw_line in output.lines() {
        let line = raw_line.trim_end();
        if !CHANGE_PREFIXES
            .iter()
            .any(|prefix| line.starts_with(prefix))
        {
            continue;
        }
        let path = normalize_changed_path(line[2..].trim());
        if !path.is_empty() {
            changed_paths.push(path);
        }
    }
    Ok(changed_paths)
}

fn restore_paths(workspace_root: &Path, paths: &[String]) -> Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut args = vec!["restore"];
    args.extend(paths.iter().map(String::as_str));
    run_command_in_dir(workspace_root, "jj", &args).map(|_| ())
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
        execution_authorization_status: inspect_execution_authorization(repo_root, workspace_name)?,
        state,
    })
}

fn cleanup_stale_watch(repo_root: &Path, workspace_name: &str) -> Result<()> {
    remove_file_if_exists(&watch_state_path(repo_root, workspace_name))?;
    remove_file_if_exists(&watch_stop_path(repo_root, workspace_name))
}

pub fn start_watch(
    repo_root: &Path,
    _config: &KimuraConfig,
    options: &WatchStartOptions,
) -> Result<WatchStartResult> {
    let workspace_name = current_workspace_name();
    let poll_interval_ms = options.poll_interval_ms;

    ensure_watch_runtime_dir(repo_root)?;
    let existing = inspect_watch(repo_root, &workspace_name)?;
    if existing.running {
        return Ok(WatchStartResult {
            already_running: true,
            status: existing,
        });
    }
    cleanup_stale_watch(repo_root, &workspace_name)?;

    let exe = env::current_exe().map_err(|source| KimuraError::Io {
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
        program: "kimura watch run".to_string(),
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
                program: "kimura watch start".to_string(),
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
    .map_err(|source| KimuraError::Io {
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
    _config: &KimuraConfig,
    options: &WatchRunOptions,
) -> Result<()> {
    let workspace_root = workspace_root_for(repo_root, &options.workspace_name)?;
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
        let authorization = load_execution_authorization(&execution_authorization_path(
            repo_root,
            &options.workspace_name,
        ))?;
        if !writes_are_authorized(
            repo_root,
            &options.workspace_name,
            authorization.as_ref(),
            &active_task_id,
        ) {
            let paths = parse_changed_paths(&workspace_root)?;
            if !paths.is_empty() {
                restore_paths(&workspace_root, &paths)?;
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
