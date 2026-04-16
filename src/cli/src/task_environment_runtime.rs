/*
@module KIMURA.RUNTIME.TASK_LAUNCH.TASK_ENVIRONMENT_RUNTIME
Owns the central task-environment runtime manager so launch surfaces emit one explicit runtime request and one centralized backend selector owns hardened or degraded execution behavior.
*/
// @fileimplements KIMURA.RUNTIME.TASK_LAUNCH.TASK_ENVIRONMENT_RUNTIME
use std::env;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde::{Deserialize, Serialize};

use crate::error::{CommandError, KimuraError, Result};
use crate::task_launch_types::SpawnedLaunchCommand;

const TASK_ENVIRONMENT_RUNTIME_BACKEND_ENV: &str = "KIMURA_TASK_ENVIRONMENT_RUNTIME_BACKEND";
const TASK_ENVIRONMENT_RUNTIME_LINUX_BWRAP_BIN_ENV: &str =
    "KIMURA_TASK_ENVIRONMENT_RUNTIME_LINUX_BWRAP_BIN";
const TASK_ENVIRONMENT_RUNTIME_LINUX_WEAKER_NESTED_ENV: &str =
    "KIMURA_TASK_ENVIRONMENT_RUNTIME_LINUX_WEAKER_NESTED";
const TASK_ENVIRONMENT_RUNTIME_REQUEST_VERSION: u32 = 1;
const DEFAULT_LINUX_BWRAP_HELPER_PATH: &str = "/usr/local/libexec/kimura/bwrap-helper";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskEnvironmentFilesystemPolicy {
    pub read_paths: Vec<PathBuf>,
    pub write_paths: Vec<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TaskEnvironmentSandboxMode {
    WorkspaceWrite,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TaskEnvironmentNetworkPolicy {
    DenyAll,
    AllowOutbound,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskEnvironmentSandboxConfig {
    pub enabled: bool,
    pub mode: TaskEnvironmentSandboxMode,
    pub fail_if_unavailable: bool,
    pub filesystem: TaskEnvironmentFilesystemPolicy,
    pub network: TaskEnvironmentNetworkPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskEnvironmentRuntimeMetadata {
    pub surface: String,
    pub preset: String,
    pub task_id: String,
    pub workspace: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskEnvironmentRuntimeRequest {
    pub version: u32,
    pub metadata: TaskEnvironmentRuntimeMetadata,
    pub command: SpawnedLaunchCommand,
    pub sandbox: TaskEnvironmentSandboxConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskEnvironmentRuntimeBackend {
    Passthrough,
    MacOsSeatbelt,
    LinuxBubblewrap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LinuxBubblewrapSupport {
    bwrap_path: PathBuf,
    helper_capable: bool,
    setpriv_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct InstallLinuxBubblewrapHelperOptions {
    pub source_path: Option<PathBuf>,
    pub target_path: Option<PathBuf>,
    pub force: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallLinuxBubblewrapHelperResult {
    pub source_path: PathBuf,
    pub target_path: PathBuf,
}

pub(crate) fn default_linux_bwrap_helper_path() -> PathBuf {
    PathBuf::from(DEFAULT_LINUX_BWRAP_HELPER_PATH)
}

pub(crate) fn install_linux_bwrap_helper(
    options: InstallLinuxBubblewrapHelperOptions,
) -> Result<InstallLinuxBubblewrapHelperResult> {
    if !cfg!(target_os = "linux") {
        return Err(KimuraError::ConfigShape(
            "`kimura runtime install-linux-bwrap-helper` is only supported on Linux".to_string(),
        ));
    }
    install_linux_bwrap_helper_with_effective_uid(options, effective_uid()?)
}

pub fn run_task_environment_runtime_with_args(args: &[String]) -> Result<ExitCode> {
    let request_path = parse_runtime_args(args)?;
    let request = read_request(&request_path)?;
    validate_request(&request)?;
    let backend = select_backend(&request)?;
    run_request_with_backend(&request_path, request, backend)
}

fn parse_runtime_args(args: &[String]) -> Result<PathBuf> {
    match args {
        [flag, path] if flag == "--config" => Ok(PathBuf::from(path)),
        _ => Err(KimuraError::ConfigShape(
            "task-environment runtime expects `--config <path>`".to_string(),
        )),
    }
}

fn read_request(path: &Path) -> Result<TaskEnvironmentRuntimeRequest> {
    let payload = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    serde_json::from_str(&payload).map_err(|source| KimuraError::JsonParse {
        path: path.to_path_buf(),
        source,
    })
}

fn validate_request(request: &TaskEnvironmentRuntimeRequest) -> Result<()> {
    if request.version != TASK_ENVIRONMENT_RUNTIME_REQUEST_VERSION {
        return Err(KimuraError::ConfigShape(format!(
            "unsupported task-environment runtime request version {}; expected {}",
            request.version, TASK_ENVIRONMENT_RUNTIME_REQUEST_VERSION
        )));
    }
    if request.metadata.surface.trim().is_empty()
        || request.metadata.preset.trim().is_empty()
        || request.metadata.task_id.trim().is_empty()
        || request.metadata.workspace.trim().is_empty()
    {
        return Err(KimuraError::ConfigShape(
            "task-environment runtime request metadata must include non-empty surface, preset, task_id, and workspace".to_string(),
        ));
    }
    Ok(())
}

fn select_backend(
    request: &TaskEnvironmentRuntimeRequest,
) -> Result<TaskEnvironmentRuntimeBackend> {
    let override_value = env::var(TASK_ENVIRONMENT_RUNTIME_BACKEND_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    match override_value.as_deref() {
        Some("passthrough") => Ok(TaskEnvironmentRuntimeBackend::Passthrough),
        Some("seatbelt") => {
            if cfg!(target_os = "macos") {
                Ok(TaskEnvironmentRuntimeBackend::MacOsSeatbelt)
            } else {
                Err(KimuraError::ConfigShape(
                    "task-environment runtime backend `seatbelt` is only supported on macOS"
                        .to_string(),
                ))
            }
        }
        Some("bubblewrap") => {
            if cfg!(target_os = "linux") {
                Ok(TaskEnvironmentRuntimeBackend::LinuxBubblewrap)
            } else {
                Err(KimuraError::ConfigShape(
                    "task-environment runtime backend `bubblewrap` is only supported on Linux"
                        .to_string(),
                ))
            }
        }
        Some(value) => Err(KimuraError::ConfigShape(format!(
            "unsupported task-environment runtime backend `{value}`; supported values: passthrough, seatbelt, bubblewrap"
        ))),
        None => select_default_backend(request),
    }
}

fn select_default_backend(
    request: &TaskEnvironmentRuntimeRequest,
) -> Result<TaskEnvironmentRuntimeBackend> {
    if !request.sandbox.enabled {
        return Ok(TaskEnvironmentRuntimeBackend::Passthrough);
    }
    select_default_backend_with(
        request,
        backend_is_available,
        cfg!(target_os = "macos"),
        cfg!(target_os = "linux"),
    )
}

fn select_default_backend_with(
    request: &TaskEnvironmentRuntimeRequest,
    is_available: impl Fn(TaskEnvironmentRuntimeBackend) -> bool,
    is_macos: bool,
    is_linux: bool,
) -> Result<TaskEnvironmentRuntimeBackend> {
    if !request.sandbox.enabled {
        return Ok(TaskEnvironmentRuntimeBackend::Passthrough);
    }
    let candidate = if is_macos {
        Some(TaskEnvironmentRuntimeBackend::MacOsSeatbelt)
    } else if is_linux {
        Some(TaskEnvironmentRuntimeBackend::LinuxBubblewrap)
    } else {
        None
    };
    match candidate {
        Some(backend) if is_available(backend) => Ok(backend),
        Some(_) if request.sandbox.fail_if_unavailable => {
            Err(KimuraError::ConfigShape(unavailable_backend_reason()))
        }
        Some(_) | None => Ok(TaskEnvironmentRuntimeBackend::Passthrough),
    }
}

fn unavailable_backend_reason() -> String {
    if cfg!(target_os = "macos") {
        "task-environment runtime could not use the hardened macOS seatbelt backend in this environment; set KIMURA_TASK_ENVIRONMENT_RUNTIME_BACKEND=passthrough only for controlled testing".to_string()
    } else if cfg!(target_os = "linux") {
        "task-environment runtime could not use the hardened Linux bubblewrap backend in this environment; set KIMURA_TASK_ENVIRONMENT_RUNTIME_BACKEND=passthrough only for controlled testing".to_string()
    } else {
        "task-environment runtime has no supported hardened backend on this platform; set KIMURA_TASK_ENVIRONMENT_RUNTIME_BACKEND=passthrough only for controlled testing".to_string()
    }
}

fn backend_is_available(backend: TaskEnvironmentRuntimeBackend) -> bool {
    match backend {
        TaskEnvironmentRuntimeBackend::Passthrough => true,
        TaskEnvironmentRuntimeBackend::MacOsSeatbelt => Path::new("/usr/bin/sandbox-exec").exists(),
        TaskEnvironmentRuntimeBackend::LinuxBubblewrap => linux_bubblewrap_support().is_some(),
    }
}

fn run_request_with_backend(
    request_path: &Path,
    request: TaskEnvironmentRuntimeRequest,
    backend: TaskEnvironmentRuntimeBackend,
) -> Result<ExitCode> {
    match backend {
        TaskEnvironmentRuntimeBackend::Passthrough => run_passthrough_command(request.command),
        TaskEnvironmentRuntimeBackend::MacOsSeatbelt => {
            run_spawned_launch(build_macos_seatbelt_command(request_path, &request)?)
        }
        TaskEnvironmentRuntimeBackend::LinuxBubblewrap => {
            ensure_linux_bubblewrap_supported()?;
            run_spawned_launch(build_linux_bubblewrap_command(&request)?)
        }
    }
}

fn run_passthrough_command(command: SpawnedLaunchCommand) -> Result<ExitCode> {
    run_spawned_launch(command)
}

fn run_spawned_launch(command: SpawnedLaunchCommand) -> Result<ExitCode> {
    let rendered_command = std::iter::once(command.program.as_str())
        .chain(command.args.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ");

    let mut child = Command::new(&command.program);
    child.current_dir(&command.cwd);
    child.args(&command.args);
    child.env_clear();
    child.envs(command.env.iter().cloned());
    let status = child.status().map_err(|source| CommandError::Spawn {
        program: rendered_command,
        source,
    })?;
    Ok(status_to_exit_code(status.code()))
}

fn build_macos_seatbelt_command(
    request_path: &Path,
    request: &TaskEnvironmentRuntimeRequest,
) -> Result<SpawnedLaunchCommand> {
    let profile_path = request_path.with_extension("seatbelt.sb");
    let profile = render_macos_seatbelt_profile(request);
    fs::write(&profile_path, profile).map_err(|source| KimuraError::Io {
        context: format!("writing {}", profile_path.display()),
        source,
    })?;
    #[cfg(unix)]
    fs::set_permissions(&profile_path, fs::Permissions::from_mode(0o600)).map_err(|source| {
        KimuraError::Io {
            context: format!("chmod {}", profile_path.display()),
            source,
        }
    })?;
    Ok(SpawnedLaunchCommand {
        program: "/usr/bin/sandbox-exec".to_string(),
        args: std::iter::once("-f".to_string())
            .chain(std::iter::once(profile_path.display().to_string()))
            .chain(std::iter::once(request.command.program.clone()))
            .chain(request.command.args.iter().cloned())
            .collect(),
        cwd: request.command.cwd.clone(),
        env: request.command.env.clone(),
    })
}

fn render_macos_seatbelt_profile(request: &TaskEnvironmentRuntimeRequest) -> String {
    let mut lines = vec![
        "(version 1)".to_string(),
        "(deny default)".to_string(),
        "(import \"system.sb\")".to_string(),
        "(allow process-exec)".to_string(),
        "(allow process-fork)".to_string(),
        "(allow signal (target self))".to_string(),
        "(allow sysctl-read)".to_string(),
        "(allow mach-lookup)".to_string(),
        "(allow file-read-metadata)".to_string(),
    ];
    for system_root in [
        "/System",
        "/usr",
        "/bin",
        "/sbin",
        "/Library",
        "/private/var/db/timezone",
    ] {
        lines.push(format!(
            "(allow file-read* (subpath {}))",
            sandbox_literal(system_root)
        ));
    }
    lines.push(format!(
        "(allow file-read* (subpath {}))",
        sandbox_literal(&request.command.cwd.display().to_string())
    ));
    lines.push(format!(
        "(allow file-write* (subpath {}))",
        sandbox_literal(&request.command.cwd.display().to_string())
    ));
    for path in &request.sandbox.filesystem.read_paths {
        lines.push(format!(
            "(allow file-read* (subpath {}))",
            sandbox_literal(&path.display().to_string())
        ));
    }
    for path in &request.sandbox.filesystem.write_paths {
        let rendered = path.display().to_string();
        lines.push(format!(
            "(allow file-read* (subpath {}))",
            sandbox_literal(&rendered)
        ));
        lines.push(format!(
            "(allow file-write* (subpath {}))",
            sandbox_literal(&rendered)
        ));
    }
    if request.sandbox.network == TaskEnvironmentNetworkPolicy::AllowOutbound {
        lines.push("(allow network-outbound)".to_string());
        lines.push("(allow network-inbound (local ip))".to_string());
    }
    lines.join("\n")
}

fn sandbox_literal(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn build_linux_bubblewrap_command(
    request: &TaskEnvironmentRuntimeRequest,
) -> Result<SpawnedLaunchCommand> {
    let support = linux_bubblewrap_support().ok_or_else(|| {
        KimuraError::ConfigShape(
            "task-environment runtime backend `bubblewrap` requires `bwrap`; install `bwrap` on the host or point KIMURA_TASK_ENVIRONMENT_RUNTIME_LINUX_BWRAP_BIN at a helper-capable bubblewrap path".to_string(),
        )
    })?;
    build_linux_bubblewrap_command_with_paths(
        request,
        &support.bwrap_path,
        support.helper_capable,
        support.setpriv_path.as_deref(),
    )
}

fn build_linux_bubblewrap_command_with_paths(
    request: &TaskEnvironmentRuntimeRequest,
    bwrap_path: &Path,
    helper_capable: bool,
    setpriv_path: Option<&Path>,
) -> Result<SpawnedLaunchCommand> {
    let weaker_nested = env_flag(TASK_ENVIRONMENT_RUNTIME_LINUX_WEAKER_NESTED_ENV);
    let system_roots = linux_bubblewrap_system_roots();
    let bind_targets = linux_bubblewrap_bind_targets(request);
    let bind_target_dirs = linux_bubblewrap_bind_target_dirs(&bind_targets, &system_roots);
    let mut bubblewrap_args = vec!["--die-with-parent".to_string(), "--new-session".to_string()];
    for dir in bind_target_dirs {
        let rendered = dir.display().to_string();
        bubblewrap_args.extend(["--dir".to_string(), rendered]);
    }
    for root in &system_roots {
        let rendered = root.display().to_string();
        bubblewrap_args.extend(["--ro-bind".to_string(), rendered.clone(), rendered]);
    }
    for path in &request.sandbox.filesystem.read_paths {
        if path.exists() {
            let rendered = path.display().to_string();
            bubblewrap_args.extend(["--ro-bind".to_string(), rendered.clone(), rendered]);
        }
    }
    for path in &request.sandbox.filesystem.write_paths {
        if path.exists() {
            let rendered = path.display().to_string();
            bubblewrap_args.extend(["--bind".to_string(), rendered.clone(), rendered]);
        }
    }
    if request.sandbox.network == TaskEnvironmentNetworkPolicy::DenyAll {
        bubblewrap_args.push("--unshare-net".to_string());
    }
    bubblewrap_args.extend(["--dev".to_string(), "/dev".to_string()]);
    bubblewrap_args.push("--unshare-pid".to_string());
    if weaker_nested {
        bubblewrap_args.extend([
            "--unshare-user".to_string(),
            "--bind".to_string(),
            "/proc".to_string(),
            "/proc".to_string(),
        ]);
    } else {
        bubblewrap_args.extend(["--proc".to_string(), "/proc".to_string()]);
    }
    bubblewrap_args.extend([
        "--chdir".to_string(),
        request.command.cwd.display().to_string(),
    ]);
    bubblewrap_args.push("--".to_string());
    bubblewrap_args.push(request.command.program.clone());
    bubblewrap_args.extend(request.command.args.iter().cloned());
    let (program, args) = if helper_capable {
        (bwrap_path.display().to_string(), bubblewrap_args)
    } else if let Some(setpriv_path) = setpriv_path {
        (
            setpriv_path.display().to_string(),
            std::iter::once("--bounding-set=-all".to_string())
                .chain(std::iter::once("--ambient-caps=-all".to_string()))
                .chain(std::iter::once("--inh-caps=-all".to_string()))
                .chain(std::iter::once(bwrap_path.display().to_string()))
                .chain(bubblewrap_args)
                .collect(),
        )
    } else {
        (bwrap_path.display().to_string(), bubblewrap_args)
    };
    Ok(SpawnedLaunchCommand {
        program,
        args,
        cwd: request.command.cwd.clone(),
        env: request.command.env.clone(),
    })
}

fn linux_bubblewrap_system_roots() -> Vec<PathBuf> {
    ["/usr", "/bin", "/sbin", "/lib", "/lib64", "/etc"]
        .into_iter()
        .map(PathBuf::from)
        .filter(|path| path.exists())
        .collect()
}

fn linux_bubblewrap_bind_targets(request: &TaskEnvironmentRuntimeRequest) -> Vec<PathBuf> {
    let mut targets = vec![request.command.cwd.clone()];
    let program_path = PathBuf::from(&request.command.program);
    if program_path.is_absolute() {
        targets.push(program_path);
    }
    targets.extend(request.sandbox.filesystem.read_paths.iter().cloned());
    targets.extend(request.sandbox.filesystem.write_paths.iter().cloned());
    targets.sort();
    targets.dedup();
    targets
}

fn linux_bubblewrap_bind_target_dirs(
    bind_targets: &[PathBuf],
    system_roots: &[PathBuf],
) -> Vec<PathBuf> {
    let mut dirs = std::collections::BTreeSet::new();
    for target in bind_targets {
        if !target.is_absolute() {
            continue;
        }
        let mut current = if target.is_dir() {
            Some(target.as_path())
        } else {
            target.parent()
        };
        while let Some(path) = current {
            if path == Path::new("/") || system_roots.iter().any(|root| root == path) {
                break;
            }
            dirs.insert(path.to_path_buf());
            current = path.parent();
        }
    }
    dirs.into_iter().collect()
}

fn linux_bubblewrap_support() -> Option<LinuxBubblewrapSupport> {
    let bwrap_path = linux_bwrap_path()?;
    Some(LinuxBubblewrapSupport {
        helper_capable: linux_bwrap_is_helper_capable(&bwrap_path),
        setpriv_path: linux_setpriv_path(),
        bwrap_path,
    })
}

fn linux_bwrap_path() -> Option<PathBuf> {
    linux_bwrap_path_with(
        env::var(TASK_ENVIRONMENT_RUNTIME_LINUX_BWRAP_BIN_ENV)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .map(PathBuf::from),
        default_linux_bwrap_helper_path(),
    )
}

fn linux_bwrap_path_with(
    env_override: Option<PathBuf>,
    canonical_helper_path: PathBuf,
) -> Option<PathBuf> {
    if let Some(path) = env_override.filter(|path| path.exists()) {
        return Some(path);
    }
    if canonical_helper_path.exists() && linux_bwrap_is_helper_capable(&canonical_helper_path) {
        return Some(canonical_helper_path);
    }
    linux_system_bwrap_path().or_else(|| {
        canonical_helper_path
            .exists()
            .then_some(canonical_helper_path)
    })
}

fn linux_system_bwrap_path() -> Option<PathBuf> {
    ["/usr/bin/bwrap", "/bin/bwrap"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.exists())
}

fn linux_bwrap_is_helper_capable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        fs::metadata(path)
            .ok()
            .map(|metadata| metadata.permissions().mode() & 0o4000 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

fn linux_setpriv_path() -> Option<PathBuf> {
    ["/usr/bin/setpriv", "/bin/setpriv"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.exists())
}

fn effective_uid() -> Result<u32> {
    let output = Command::new("/usr/bin/id")
        .arg("-u")
        .output()
        .map_err(|source| CommandError::Spawn {
            program: "/usr/bin/id".to_string(),
            source,
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(CommandError::Failed {
            program: "/usr/bin/id -u".to_string(),
            stderr: if stderr.is_empty() {
                String::new()
            } else {
                format!(": {stderr}")
            },
        }
        .into());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.trim().parse::<u32>().map_err(|_| {
        KimuraError::ConfigShape(format!(
            "could not determine effective uid from `/usr/bin/id -u`: {}",
            stdout.trim()
        ))
    })
}

fn install_linux_bwrap_helper_with_effective_uid(
    options: InstallLinuxBubblewrapHelperOptions,
    effective_uid: u32,
) -> Result<InstallLinuxBubblewrapHelperResult> {
    if effective_uid != 0 {
        return Err(KimuraError::ConfigShape(
            "`kimura runtime install-linux-bwrap-helper` must run as root; rerun it with `sudo`"
                .to_string(),
        ));
    }
    let source_path = options.source_path.unwrap_or_else(|| {
        linux_system_bwrap_path().unwrap_or_else(|| PathBuf::from("/usr/bin/bwrap"))
    });
    if !source_path.exists() {
        return Err(KimuraError::ConfigShape(format!(
            "cannot install Linux bubblewrap helper because source bwrap binary is missing: {}",
            source_path.display()
        )));
    }
    let target_path = options
        .target_path
        .unwrap_or_else(default_linux_bwrap_helper_path);
    if target_path.exists() && !options.force {
        return Err(KimuraError::ConfigShape(format!(
            "Linux bubblewrap helper already exists at {}; rerun with --force to replace it",
            target_path.display()
        )));
    }
    let parent = target_path.parent().ok_or_else(|| {
        KimuraError::ConfigShape(format!(
            "Linux bubblewrap helper target has no parent directory: {}",
            target_path.display()
        ))
    })?;
    fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
        context: format!("creating {}", parent.display()),
        source,
    })?;
    let temp_path = parent.join(format!(
        ".{}.tmp-{}",
        target_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("bwrap-helper"),
        std::process::id()
    ));
    if temp_path.exists() {
        fs::remove_file(&temp_path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", temp_path.display()),
            source,
        })?;
    }
    fs::copy(&source_path, &temp_path).map_err(|source| KimuraError::Io {
        context: format!(
            "copying {} to {}",
            source_path.display(),
            temp_path.display()
        ),
        source,
    })?;
    #[cfg(unix)]
    fs::set_permissions(&temp_path, fs::Permissions::from_mode(0o4755)).map_err(|source| {
        KimuraError::Io {
            context: format!("chmod {}", temp_path.display()),
            source,
        }
    })?;
    if target_path.exists() {
        fs::remove_file(&target_path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", target_path.display()),
            source,
        })?;
    }
    fs::rename(&temp_path, &target_path).map_err(|source| KimuraError::Io {
        context: format!(
            "renaming {} to {}",
            temp_path.display(),
            target_path.display()
        ),
        source,
    })?;
    Ok(InstallLinuxBubblewrapHelperResult {
        source_path,
        target_path,
    })
}

fn ensure_linux_bubblewrap_supported() -> Result<()> {
    if !cfg!(target_os = "linux") {
        return Ok(());
    }
    if linux_runtime_is_sysbox() {
        return Err(KimuraError::ConfigShape(
            "task-environment runtime backend `bubblewrap` is not supported inside Sysbox-isolated containers; run the Linux runtime on the host or use passthrough only for controlled testing".to_string(),
        ));
    }
    if let Some(reason) = linux_bubblewrap_unavailable_reason(
        linux_bubblewrap_support().as_ref(),
        linux_unprivileged_userns_available(),
    ) {
        return Err(KimuraError::ConfigShape(reason));
    }
    Ok(())
}

fn linux_runtime_is_sysbox() -> bool {
    Path::new("/.dockerenv").exists()
        && fs::read_to_string("/proc/self/mountinfo")
            .ok()
            .map(|contents| {
                contents.contains("sysboxfs")
                    || contents.contains("/var/lib/sysbox/")
                    || contents.contains("sysbox-runc")
            })
            .unwrap_or(false)
}

fn linux_unprivileged_userns_available() -> Option<bool> {
    let unshare_path = ["/usr/bin/unshare", "/bin/unshare"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.exists())?;
    let mut command = if let Some(setpriv_path) = linux_setpriv_path() {
        let mut command = Command::new(setpriv_path);
        command.args([
            "--bounding-set=-all",
            "--ambient-caps=-all",
            "--inh-caps=-all",
        ]);
        command.arg(unshare_path);
        command
    } else {
        Command::new(unshare_path)
    };
    command.args(["-Ur", "true"]);
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    command.status().ok().map(|status| status.success())
}

fn linux_bubblewrap_unavailable_reason(
    support: Option<&LinuxBubblewrapSupport>,
    unprivileged_userns_available: Option<bool>,
) -> Option<String> {
    let support = support?;
    if !support.helper_capable && matches!(unprivileged_userns_available, Some(false)) {
        Some(
            "task-environment runtime backend `bubblewrap` requires either unprivileged user namespaces or a helper-capable bubblewrap binary; run `sudo kimura runtime install-linux-bwrap-helper` or point KIMURA_TASK_ENVIRONMENT_RUNTIME_LINUX_BWRAP_BIN at a setuid-root bubblewrap helper on hosts such as Ubuntu VPSes that restrict unprivileged userns".to_string(),
        )
    } else {
        None
    }
}

fn status_to_exit_code(code: Option<i32>) -> ExitCode {
    match code {
        Some(value) if (0..=255).contains(&value) => ExitCode::from(value as u8),
        Some(_) | None => ExitCode::from(1),
    }
}

fn env_flag(key: &str) -> bool {
    env::var(key)
        .ok()
        .map(|value| {
            let trimmed = value.trim();
            matches!(trimmed, "1" | "true" | "TRUE" | "yes" | "YES" | "on" | "ON")
        })
        .unwrap_or(false)
}

#[cfg(test)]
fn write_request(path: &PathBuf, request: &TaskEnvironmentRuntimeRequest) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    let payload =
        serde_json::to_string_pretty(request).map_err(|source| KimuraError::JsonSerialize {
            context: format!(
                "serializing task-environment runtime request for {}",
                path.display()
            ),
            source,
        })?;
    fs::write(path, payload).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|source| {
        KimuraError::Io {
            context: format!("chmod {}", path.display()),
            source,
        }
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard, OnceLock};

    fn lock_env() -> MutexGuard<'static, ()> {
        static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        ENV_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .expect("lock env")
    }

    fn sample_request(fail_if_unavailable: bool) -> TaskEnvironmentRuntimeRequest {
        TaskEnvironmentRuntimeRequest {
            version: TASK_ENVIRONMENT_RUNTIME_REQUEST_VERSION,
            metadata: TaskEnvironmentRuntimeMetadata {
                surface: "work".to_string(),
                preset: "codex-work".to_string(),
                task_id: "2".to_string(),
                workspace: "task-2".to_string(),
            },
            command: SpawnedLaunchCommand {
                program: "/bin/sh".to_string(),
                args: vec!["-lc".to_string(), "printf ok".to_string()],
                cwd: PathBuf::from("/tmp"),
                env: vec![("FOO".to_string(), "bar".to_string())],
            },
            sandbox: TaskEnvironmentSandboxConfig {
                enabled: true,
                mode: TaskEnvironmentSandboxMode::WorkspaceWrite,
                fail_if_unavailable,
                filesystem: TaskEnvironmentFilesystemPolicy {
                    read_paths: vec![PathBuf::from("/tmp/read")],
                    write_paths: vec![PathBuf::from("/tmp/write")],
                },
                network: TaskEnvironmentNetworkPolicy::DenyAll,
            },
        }
    }

    // @verifies TASK_LAUNCH.RUNTIME.REQUESTS_ARE_VERSIONED_AND_METADATA_BEARING
    #[test]
    fn request_validation_requires_versioned_metadata() {
        let _guard = lock_env();
        let request = sample_request(true);
        assert!(validate_request(&request).is_ok());

        let mut invalid = sample_request(true);
        invalid.version = 99;
        assert!(validate_request(&invalid).is_err());

        let mut missing = sample_request(true);
        missing.metadata.surface.clear();
        assert!(validate_request(&missing).is_err());
    }

    // @verifies TASK_LAUNCH.RUNTIME.SELECTS_BACKEND_CENTRALLY
    #[test]
    fn explicit_backend_override_selects_passthrough_backend() {
        let _guard = lock_env();
        let request = sample_request(true);
        std::env::set_var(TASK_ENVIRONMENT_RUNTIME_BACKEND_ENV, "passthrough");
        let backend = select_backend(&request).expect("backend");
        std::env::remove_var(TASK_ENVIRONMENT_RUNTIME_BACKEND_ENV);
        assert_eq!(backend, TaskEnvironmentRuntimeBackend::Passthrough);
    }

    // @verifies TASK_LAUNCH.RUNTIME.FAILS_CLOSED_WHEN_REQUIRED_BACKEND_UNAVAILABLE
    #[test]
    fn required_hardened_backend_fails_closed_when_unimplemented() {
        let _guard = lock_env();
        let request = sample_request(true);
        let error = select_default_backend_with(&request, |_| false, true, false)
            .expect_err("missing hardened backend should fail");
        let message = error.to_string();
        assert!(message.contains("could not use"));
        assert!(message.contains("passthrough"));
    }

    // @verifies TASK_LAUNCH.RUNTIME.NONREQUIRED_BACKEND_CAN_FALL_BACK_TO_PASSTHROUGH
    #[test]
    fn nonrequired_backend_can_fall_back_to_passthrough() {
        let _guard = lock_env();
        let request = sample_request(false);
        assert_eq!(
            select_default_backend_with(&request, |_| false, true, false)
                .expect("passthrough fallback"),
            TaskEnvironmentRuntimeBackend::Passthrough
        );
    }

    // @verifies TASK_LAUNCH.RUNTIME.ENTRYPOINT_REQUIRES_CONFIG_FLAG
    #[test]
    fn parse_runtime_args_requires_config_flag() {
        let _guard = lock_env();
        let error = parse_runtime_args(&[]).expect_err("missing config should fail");
        assert!(error.to_string().contains("--config"));
    }

    // @verifies TASK_LAUNCH.RUNTIME.PASSTHROUGH_BACKEND_RETURNS_CHILD_EXIT_AND_SANITIZES_PARENT_ENV
    #[test]
    fn passthrough_command_returns_child_exit_code() {
        let _guard = lock_env();
        let code = run_passthrough_command(SpawnedLaunchCommand {
            program: "/bin/sh".to_string(),
            args: vec!["-lc".to_string(), "exit 7".to_string()],
            cwd: env::temp_dir(),
            env: Vec::new(),
        })
        .expect("passthrough command");
        assert_eq!(code, ExitCode::from(7));
    }

    // @verifies TASK_LAUNCH.RUNTIME.PASSTHROUGH_BACKEND_RETURNS_CHILD_EXIT_AND_SANITIZES_PARENT_ENV
    #[test]
    fn passthrough_command_does_not_inherit_parent_env() {
        let _guard = lock_env();
        std::env::set_var("KIMURA_RUNTIME_LEAK_TEST", "host-value");
        let code = run_passthrough_command(SpawnedLaunchCommand {
            program: "/bin/sh".to_string(),
            args: vec![
                "-lc".to_string(),
                "test -z \"$KIMURA_RUNTIME_LEAK_TEST\" && test \"$FOO\" = child-value".to_string(),
            ],
            cwd: env::temp_dir(),
            env: vec![("FOO".to_string(), "child-value".to_string())],
        })
        .expect("passthrough command");
        std::env::remove_var("KIMURA_RUNTIME_LEAK_TEST");
        assert_eq!(code, ExitCode::SUCCESS);
    }

    // @verifies TASK_LAUNCH.RUNTIME.SELECTS_BACKEND_CENTRALLY
    #[test]
    fn unsupported_backend_override_fails() {
        let _guard = lock_env();
        let request = sample_request(true);
        std::env::set_var(TASK_ENVIRONMENT_RUNTIME_BACKEND_ENV, "nope");
        let error = select_backend(&request).expect_err("unsupported backend should fail");
        std::env::remove_var(TASK_ENVIRONMENT_RUNTIME_BACKEND_ENV);
        assert!(error
            .to_string()
            .contains("unsupported task-environment runtime backend"));
    }

    // @verifies TASK_LAUNCH.RUNTIME.MACOS_BACKEND_COMPILES_SEATBELT_LAUNCH
    #[test]
    fn macos_backend_compiles_seatbelt_launch() {
        let _guard = lock_env();
        let temp_root = env::temp_dir().join("kimura-seatbelt-test");
        let _ = fs::create_dir_all(&temp_root);
        let request_path = temp_root.join("request.json");
        let request = sample_request(true);
        let command = build_macos_seatbelt_command(&request_path, &request).expect("seatbelt");
        assert_eq!(command.program, "/usr/bin/sandbox-exec");
        assert_eq!(command.args[0], "-f");
        let profile_path = PathBuf::from(&command.args[1]);
        let profile = fs::read_to_string(profile_path).expect("seatbelt profile");
        assert!(profile.contains("(deny default)"));
        assert!(profile.contains("(allow process-exec)"));
        assert!(!profile.contains("(allow network-outbound)"));
        assert!(profile.contains(&request.command.cwd.display().to_string()));
    }

    // @verifies TASK_LAUNCH.RUNTIME.LINUX_BACKEND_COMPILES_BUBBLEWRAP_LAUNCH
    #[test]
    fn linux_backend_compiles_bubblewrap_launch() {
        let _guard = lock_env();
        std::env::remove_var(TASK_ENVIRONMENT_RUNTIME_LINUX_WEAKER_NESTED_ENV);
        let request = sample_request(true);
        let command = build_linux_bubblewrap_command_with_paths(
            &request,
            Path::new("/usr/bin/bwrap"),
            false,
            Some(Path::new("/usr/bin/setpriv")),
        )
        .expect("bubblewrap");
        assert_eq!(command.program, "/usr/bin/setpriv");
        assert_eq!(command.args[0], "--bounding-set=-all");
        assert_eq!(command.args[1], "--ambient-caps=-all");
        assert_eq!(command.args[2], "--inh-caps=-all");
        assert_eq!(command.args[3], "/usr/bin/bwrap");
        assert!(command.args.iter().any(|arg| arg == "--die-with-parent"));
        assert!(command.args.iter().any(|arg| arg == "--dev"));
        assert!(command.args.iter().any(|arg| arg == "--unshare-pid"));
        assert!(command.args.iter().any(|arg| arg == "--proc"));
        assert!(command.args.iter().any(|arg| arg == "--unshare-net"));
        assert!(!command
            .args
            .windows(3)
            .any(|window| window == ["--ro-bind", "/", "/"]));
        assert!(command.args.iter().any(|arg| arg == "--"));
        assert!(command.args.iter().any(|arg| arg == "/bin/sh"));
    }

    // @verifies TASK_LAUNCH.RUNTIME.LINUX_BACKEND_SUPPORTS_WEAKER_NESTED_CONTAINER_MODE
    #[test]
    fn linux_backend_supports_weaker_nested_container_mode() {
        let _guard = lock_env();
        std::env::set_var(TASK_ENVIRONMENT_RUNTIME_LINUX_WEAKER_NESTED_ENV, "1");
        let request = sample_request(true);
        let command = build_linux_bubblewrap_command_with_paths(
            &request,
            Path::new("/usr/bin/bwrap"),
            false,
            None,
        )
        .expect("bubblewrap");
        std::env::remove_var(TASK_ENVIRONMENT_RUNTIME_LINUX_WEAKER_NESTED_ENV);
        assert_eq!(command.program, "/usr/bin/bwrap");
        assert!(command.args.iter().any(|arg| arg == "--unshare-user"));
        assert!(!command.args.iter().any(|arg| arg == "--proc"));
        assert!(command
            .args
            .windows(3)
            .any(|window| window == ["--bind", "/proc", "/proc"]));
    }

    // @verifies TASK_LAUNCH.RUNTIME.LINUX_BACKEND_SUPPORTS_HELPER_CAPABLE_BUBBLEWRAP
    #[test]
    fn linux_backend_prefers_helper_capable_bwrap_directly() {
        let _guard = lock_env();
        let request = sample_request(true);
        let command = build_linux_bubblewrap_command_with_paths(
            &request,
            Path::new("/tmp/bwrap-helper"),
            true,
            Some(Path::new("/usr/bin/setpriv")),
        )
        .expect("bubblewrap");
        assert_eq!(command.program, "/tmp/bwrap-helper");
        assert!(!command.args.iter().any(|arg| arg == "--bounding-set=-all"));
        assert!(command.args.iter().any(|arg| arg == "--proc"));
    }

    // @verifies TASK_LAUNCH.RUNTIME.LINUX_BACKEND_AUTODETECTS_CANONICAL_HELPER_PATH
    #[test]
    fn linux_backend_autodetects_canonical_helper_before_system_bwrap() {
        let helper_root =
            env::temp_dir().join(format!("kimura-bwrap-helper-{}", std::process::id()));
        let helper_path = helper_root.join("bwrap-helper");
        fs::create_dir_all(&helper_root).expect("helper dir");
        fs::write(&helper_path, "#!/bin/sh\n").expect("helper file");
        #[cfg(unix)]
        fs::set_permissions(&helper_path, fs::Permissions::from_mode(0o4755))
            .expect("chmod helper");
        let selected = linux_bwrap_path_with(None, helper_path.clone()).expect("selected path");
        let _ = fs::remove_file(&helper_path);
        let _ = fs::remove_dir_all(&helper_root);
        assert_eq!(selected, helper_path);
    }

    // @verifies TASK_LAUNCH.RUNTIME.LINUX_BACKEND_FAILS_WITH_HELPER_GUIDANCE_WHEN_UNPRIVILEGED_USERNS_BLOCKED
    #[test]
    fn helper_requirement_error_mentions_helper_path_guidance() {
        let support = LinuxBubblewrapSupport {
            bwrap_path: PathBuf::from("/usr/bin/bwrap"),
            helper_capable: false,
            setpriv_path: Some(PathBuf::from("/usr/bin/setpriv")),
        };
        let message = linux_bubblewrap_unavailable_reason(Some(&support), Some(false))
            .expect("helper guidance");
        assert!(message.contains("install-linux-bwrap-helper"));
        assert!(message.contains("KIMURA_TASK_ENVIRONMENT_RUNTIME_LINUX_BWRAP_BIN"));
        assert!(message.contains("setuid-root bubblewrap helper"));
    }

    // @verifies TASK_LAUNCH.RUNTIME.LINUX_HELPER_INSTALL_COMMAND_WRITES_CANONICAL_HELPER_COPY
    #[test]
    fn install_linux_bwrap_helper_writes_setuid_copy() {
        let root = env::temp_dir().join(format!(
            "kimura-install-bwrap-helper-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("root");
        let source = root.join("bwrap-source");
        let target = root.join("libexec").join("kimura").join("bwrap-helper");
        fs::write(&source, "probe-helper").expect("write source");
        let result = install_linux_bwrap_helper_with_effective_uid(
            InstallLinuxBubblewrapHelperOptions {
                source_path: Some(source.clone()),
                target_path: Some(target.clone()),
                force: false,
            },
            0,
        )
        .expect("install helper");
        assert_eq!(result.source_path, source);
        assert_eq!(result.target_path, target);
        assert_eq!(
            fs::read_to_string(&result.target_path).expect("read target"),
            "probe-helper"
        );
        #[cfg(unix)]
        {
            let mode = fs::metadata(&result.target_path)
                .expect("target metadata")
                .permissions()
                .mode();
            assert_eq!(mode & 0o755, 0o755);
        }
        let _ = fs::remove_dir_all(&root);
    }

    // @verifies TASK_LAUNCH.RUNTIME.LINUX_HELPER_INSTALL_COMMAND_REQUIRES_ROOT
    #[test]
    fn install_linux_bwrap_helper_requires_root() {
        let error = install_linux_bwrap_helper_with_effective_uid(
            InstallLinuxBubblewrapHelperOptions {
                source_path: Some(PathBuf::from("/usr/bin/bwrap")),
                target_path: Some(env::temp_dir().join("kimura-nonroot-bwrap-helper")),
                force: false,
            },
            1000,
        )
        .expect_err("non-root install should fail");
        assert!(error.to_string().contains("rerun it with `sudo`"));
    }

    // @verifies TASK_LAUNCH.RUNTIME.RUNTIME_BIN_READS_REQUEST_AND_RUNS_SELECTED_BACKEND
    #[test]
    fn runtime_entrypoint_reads_request_and_runs_selected_backend() {
        let _guard = lock_env();
        let root =
            env::temp_dir().join(format!("kimura-runtime-entrypoint-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("root");
        let cwd = root.join("cwd");
        fs::create_dir_all(&cwd).expect("cwd");
        let request_path = root.join("request.json");
        let request = TaskEnvironmentRuntimeRequest {
            version: TASK_ENVIRONMENT_RUNTIME_REQUEST_VERSION,
            metadata: TaskEnvironmentRuntimeMetadata {
                surface: "work".to_string(),
                preset: "codex-work".to_string(),
                task_id: "7".to_string(),
                workspace: cwd.display().to_string(),
            },
            command: SpawnedLaunchCommand {
                program: "/bin/sh".to_string(),
                args: vec!["-lc".to_string(), "exit 9".to_string()],
                cwd: cwd.clone(),
                env: Vec::new(),
            },
            sandbox: TaskEnvironmentSandboxConfig {
                enabled: false,
                mode: TaskEnvironmentSandboxMode::WorkspaceWrite,
                fail_if_unavailable: false,
                filesystem: TaskEnvironmentFilesystemPolicy {
                    read_paths: vec![cwd.clone()],
                    write_paths: vec![cwd],
                },
                network: TaskEnvironmentNetworkPolicy::DenyAll,
            },
        };
        write_request(&request_path, &request).expect("write request");
        let args = vec!["--config".to_string(), request_path.display().to_string()];
        let code = run_task_environment_runtime_with_args(&args).expect("runtime entrypoint");
        let _ = fs::remove_dir_all(&root);
        assert_eq!(code, ExitCode::from(9));
    }
}
