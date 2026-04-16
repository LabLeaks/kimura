/**
@module KIMURA.RUNTIME.WATCH
Reconciles observed JJ-visible changes against runtime policy rather than inventing an independent watcher-specific rule system.
*/
// @fileimplements KIMURA.RUNTIME.WATCH
/**
@module KIMURA.RUNTIME.WATCH.RECONCILER
Enforces the do/try write contract by restoring unauthorized JJ-visible changes while leaving JJ-ignored byproducts outside the product boundary.
*/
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
use crate::execution_auth::inspect_execution_authorization;
use crate::model::{
    KimuraConfig, WatchRuntimeState, WatchStartResult, WatchStatusResult, WatchStopResult,
};
use crate::vcs::{jj_changed_paths, jj_restore_paths};
use crate::wire::WatchRuntimeStateDto;
use crate::workspace::read_workspace_state;
use crate::workspace_discovery::workspace_root_for;
use crate::write_policy::inspect_workspace_write_policy;

#[cfg(unix)]
unsafe extern "C" {
    fn setsid() -> i32;
}

#[derive(Debug, Clone)]
pub struct WatchStartOptions {
    pub poll_interval_ms: u64,
    pub workspace_override: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WatchRunOptions {
    pub workspace_name: String,
    pub poll_interval_ms: u64,
}

#[derive(Debug, Clone)]
pub struct RepoWatchRunOptions {
    pub poll_interval_ms: u64,
}

const REPO_WATCH_SCOPE: &str = "repo";

fn watch_scope(workspace_override: Option<&str>) -> Result<&str> {
    match workspace_override {
        Some(scope) if scope.trim().is_empty() => Err(KimuraError::ConfigShape(
            "watch workspace override cannot be empty".to_string(),
        )),
        Some(scope) => Ok(scope),
        None => Ok(REPO_WATCH_SCOPE),
    }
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

fn is_repo_scope(scope: &str) -> bool {
    scope == REPO_WATCH_SCOPE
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
    let dto = WatchRuntimeStateDto::from(state);
    let rendered = toml::to_string(&dto).map_err(|source| KimuraError::TomlSerialize {
        context: format!("watch state {}", path.display()),
        source,
    })?;

    // The watch loop must survive `.kimura` deletion during runtime so it can
    // recreate its state surface and keep restoring unauthorized writes.
    for _ in 0..20 {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
                context: format!("creating {}", parent.display()),
                source,
            })?;
        }
        match fs::write(path, &rendered) {
            Ok(()) => return Ok(()),
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
                thread::sleep(Duration::from_millis(10));
                continue;
            }
            Err(source) => {
                return Err(KimuraError::Io {
                    context: format!("writing {}", path.display()),
                    source,
                });
            }
        }
    }

    Err(KimuraError::Io {
        context: format!("writing {}", path.display()),
        source: std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "watch runtime directory disappeared during write",
        ),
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

fn heartbeat_is_fresh(state: &WatchRuntimeState) -> bool {
    let Ok(heartbeat_at) = DateTime::parse_from_rfc3339(&state.heartbeat_at) else {
        return false;
    };
    let heartbeat_at = heartbeat_at.with_timezone(&Utc);
    let freshness_window_ms = state.poll_interval_ms.saturating_mul(4).max(2_000);
    heartbeat_at + ChronoDuration::milliseconds(freshness_window_ms as i64) > Utc::now()
}

fn inspect_watch(repo_root: &Path, scope: &str) -> Result<WatchStatusResult> {
    let state_path = watch_state_path(repo_root, scope);
    let stop_path = watch_stop_path(repo_root, scope);
    let state = load_runtime_state(&state_path)?;
    let running = state.as_ref().map(heartbeat_is_fresh).unwrap_or(false);

    Ok(WatchStatusResult {
        scope: scope.to_string(),
        state_path,
        stop_path: stop_path.clone(),
        running,
        stop_requested: stop_path.exists(),
        execution_authorization_status: if is_repo_scope(scope) {
            None
        } else {
            Some(inspect_execution_authorization(repo_root, scope)?)
        },
        state,
    })
}

fn cleanup_stale_watch(repo_root: &Path, scope: &str) -> Result<()> {
    remove_file_if_exists(&watch_state_path(repo_root, scope))?;
    remove_file_if_exists(&watch_stop_path(repo_root, scope))
}

fn repo_watched_workspaces(repo_root: &Path) -> Result<Vec<String>> {
    let workspaces_dir = repo_root.join(".kimura").join("workspaces");
    let Ok(entries) = fs::read_dir(&workspaces_dir) else {
        return Ok(Vec::new());
    };
    let mut workspaces = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("reading {}", workspaces_dir.display()),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        let state = read_workspace_state(&path)?;
        if state.task_id.trim().is_empty() {
            continue;
        }
        let Some(workspace_name) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        if workspace_root_for(repo_root, workspace_name).is_ok() {
            workspaces.push(workspace_name.to_string());
        }
    }
    workspaces.sort();
    workspaces.dedup();
    Ok(workspaces)
}

pub fn start_watch(
    repo_root: &Path,
    _config: &KimuraConfig,
    options: &WatchStartOptions,
) -> Result<WatchStartResult> {
    let scope = watch_scope(options.workspace_override.as_deref())?;
    let poll_interval_ms = options.poll_interval_ms;

    ensure_watch_runtime_dir(repo_root)?;
    let existing = inspect_watch(repo_root, scope)?;
    if existing.running {
        return Ok(WatchStartResult {
            already_running: true,
            status: existing,
        });
    }
    cleanup_stale_watch(repo_root, scope)?;

    let exe = env::current_exe().map_err(|source| KimuraError::Io {
        context: "resolving current executable".to_string(),
        source,
    })?;
    let mut command = Command::new(exe);
    command.current_dir(repo_root);
    if is_repo_scope(scope) {
        command.args([
            "watch",
            "run-repo",
            "--poll-ms",
            &poll_interval_ms.to_string(),
        ]);
    } else {
        command.args([
            "watch",
            "run",
            "--workspace",
            scope,
            "--poll-ms",
            &poll_interval_ms.to_string(),
        ]);
    }
    command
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
        let status = inspect_watch(repo_root, scope)?;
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

pub fn watch_status(
    repo_root: &Path,
    workspace_override: Option<&str>,
) -> Result<WatchStatusResult> {
    inspect_watch(repo_root, watch_scope(workspace_override)?)
}

pub fn stop_watch(repo_root: &Path, workspace_override: Option<&str>) -> Result<WatchStopResult> {
    let scope = watch_scope(workspace_override)?;
    ensure_watch_runtime_dir(repo_root)?;

    let status = inspect_watch(repo_root, scope)?;
    if !status.running {
        cleanup_stale_watch(repo_root, scope)?;
        return Ok(WatchStopResult {
            stopped: false,
            status: inspect_watch(repo_root, scope)?,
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
        let status = inspect_watch(repo_root, scope)?;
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

pub fn run_repo_watch_loop(
    repo_root: &Path,
    _config: &KimuraConfig,
    options: &RepoWatchRunOptions,
) -> Result<()> {
    ensure_watch_runtime_dir(repo_root)?;
    let state_path = watch_state_path(repo_root, REPO_WATCH_SCOPE);
    let stop_path = watch_stop_path(repo_root, REPO_WATCH_SCOPE);
    remove_file_if_exists(&stop_path)?;

    let observed_workspaces = repo_watched_workspaces(repo_root)?;
    let mut state = WatchRuntimeState {
        scope: REPO_WATCH_SCOPE.to_string(),
        pid: std::process::id(),
        repo_root: repo_root.display().to_string(),
        poll_interval_ms: options.poll_interval_ms,
        started_at: now_rfc3339(),
        heartbeat_at: now_rfc3339(),
        observed_workspaces,
        last_restore_at: String::new(),
        last_restore_workspace: String::new(),
        last_restore_paths: Vec::new(),
    };
    write_runtime_state(&state_path, &state)?;

    loop {
        if stop_path.exists() {
            break;
        }

        let workspaces = repo_watched_workspaces(repo_root)?;
        state.observed_workspaces = workspaces.clone();
        for workspace_name in workspaces {
            let workspace_root = workspace_root_for(repo_root, &workspace_name)?;
            let write_policy = inspect_workspace_write_policy(repo_root, &workspace_name)?;
            if !write_policy.authorization_status.writes_authorized {
                let paths = jj_changed_paths(&workspace_root)?;
                if !paths.is_empty() {
                    jj_restore_paths(&workspace_root, &paths)?;
                    state.last_restore_at = now_rfc3339();
                    state.last_restore_workspace = workspace_name;
                    state.last_restore_paths = paths;
                }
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

// @implements KIMURA.RUNTIME.WATCH.RECONCILER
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
        scope: options.workspace_name.clone(),
        pid: std::process::id(),
        repo_root: repo_root.display().to_string(),
        poll_interval_ms: options.poll_interval_ms,
        started_at: now_rfc3339(),
        heartbeat_at: now_rfc3339(),
        observed_workspaces: Vec::new(),
        last_restore_at: String::new(),
        last_restore_workspace: String::new(),
        last_restore_paths: Vec::new(),
    };
    write_runtime_state(&state_path, &state)?;

    loop {
        if stop_path.exists() {
            break;
        }

        let write_policy = inspect_workspace_write_policy(repo_root, &options.workspace_name)?;
        if !write_policy.authorization_status.writes_authorized {
            let paths = jj_changed_paths(&workspace_root)?;
            if !paths.is_empty() {
                jj_restore_paths(&workspace_root, &paths)?;
                state.last_restore_at = now_rfc3339();
                state.last_restore_workspace = options.workspace_name.clone();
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
