/*
@module KIMURA.RUNTIME.TASK_LAUNCH.PRESETS.CODEX
Will own named Codex presets that prepare task-local context and generated Codex config before launching Codex as an explicit task-context command.
*/
// @fileimplements KIMURA.RUNTIME.TASK_LAUNCH.PRESETS.CODEX
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::Result;
use crate::task_launch_types::TaskLaunchSurface;

pub(super) const ORDINARY_TEMPLATE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/agents/codex/templates/kimura_ordinary.toml"
));
pub(super) const PRIVILEGED_REVIEW_TEMPLATE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/agents/codex/templates/kimura_privileged_review.toml"
));

#[derive(Debug, Deserialize)]
pub(super) struct CodexTemplate {
    pub(super) model_reasoning_effort: String,
    pub(super) developer_instructions: String,
}

#[derive(Debug, Clone)]
pub(super) struct LaunchBinary {
    pub(super) path: PathBuf,
}

#[derive(Debug, Clone)]
pub(super) struct CodexLaunchPaths {
    pub(super) auth_home: PathBuf,
    pub(super) support_root: PathBuf,
}

pub(super) const CODEX_HOME_FILES: &[&str] = &["auth.json", "installation_id"];

pub(super) fn codex_binary() -> String {
    std::env::var("KIMURA_CODEX_BIN")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "codex".to_string())
}

pub(super) fn load_template(contents: &str, context: &str) -> Result<CodexTemplate> {
    toml::from_str(contents).map_err(|source| crate::error::KimuraError::TomlParse {
        path: PathBuf::from(context),
        source,
    })
}

pub(super) fn repo_root_for_workspace(workspace_root: &Path) -> Option<PathBuf> {
    if workspace_root.join("kimura.toml").is_file() {
        return Some(workspace_root.to_path_buf());
    }
    workspace_root.parent()?.parent().map(Path::to_path_buf)
}

fn codex_runtime_home(
    state_root: &Path,
    task_id: &str,
    workspace_name: &str,
    surface: TaskLaunchSurface,
) -> PathBuf {
    state_root
        .join("codex-launch")
        .join(surface.as_str())
        .join(format!("{task_id}-{workspace_name}"))
}

pub(super) fn codex_launch_paths(
    state_root: &Path,
    task_id: &str,
    workspace_name: &str,
    surface: TaskLaunchSurface,
) -> CodexLaunchPaths {
    let root = codex_runtime_home(state_root, task_id, workspace_name, surface);
    CodexLaunchPaths {
        auth_home: root.join("home"),
        support_root: root.join("support"),
    }
}

fn codex_auth_source_home() -> Option<PathBuf> {
    std::env::var_os("KIMURA_CODEX_AUTH_SOURCE")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn ambient_codex_home() -> Option<PathBuf> {
    if let Some(path) = codex_auth_source_home() {
        return Some(path);
    }
    if let Some(path) = std::env::var_os("CODEX_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
    {
        return Some(path);
    }

    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .map(|home| home.join(".codex"))
}

pub(super) fn stage_isolated_codex_home(destination: &Path) -> Result<()> {
    fs::create_dir_all(destination).map_err(|source| crate::error::KimuraError::Io {
        context: format!("creating {}", destination.display()),
        source,
    })?;
    if let Some(source_home) = ambient_codex_home() {
        for name in CODEX_HOME_FILES {
            let source = source_home.join(name);
            if !source.exists() {
                continue;
            }
            fs::copy(&source, destination.join(name)).map_err(|source_err| {
                crate::error::KimuraError::Io {
                    context: format!("copying {} to {}", source.display(), destination.display()),
                    source: source_err,
                }
            })?;
        }
    }
    fs::create_dir_all(destination.join("memories")).map_err(|source| {
        crate::error::KimuraError::Io {
            context: format!("creating {}", destination.join("memories").display()),
            source,
        }
    })?;
    fs::create_dir_all(destination.join("sessions")).map_err(|source| {
        crate::error::KimuraError::Io {
            context: format!("creating {}", destination.join("sessions").display()),
            source,
        }
    })?;
    Ok(())
}

pub(super) fn current_kimura_binary() -> Option<LaunchBinary> {
    let path = std::env::current_exe().ok()?;
    Some(LaunchBinary { path })
}

pub(super) fn binary_on_path(name: &str) -> Option<LaunchBinary> {
    let candidate = Path::new(name);
    if candidate.is_absolute() && candidate.exists() {
        return Some(LaunchBinary {
            path: candidate.to_path_buf(),
        });
    }
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        let resolved = directory.join(name);
        if resolved.is_file() {
            return Some(LaunchBinary { path: resolved });
        }
    }
    None
}

pub(super) fn stage_binary_shim(root: &Path, name: &str, binary: &LaunchBinary) -> Result<PathBuf> {
    let shim_dir = root.join("bin");
    fs::create_dir_all(&shim_dir).map_err(|source| crate::error::KimuraError::Io {
        context: format!("creating {}", shim_dir.display()),
        source,
    })?;
    let shim_path = shim_dir.join(name);
    fs::write(
        &shim_path,
        format!("#!/bin/sh\nexec \"{}\" \"$@\"\n", binary.path.display()),
    )
    .map_err(|source| crate::error::KimuraError::Io {
        context: format!("writing {}", shim_path.display()),
        source,
    })?;
    #[cfg(unix)]
    fs::set_permissions(&shim_path, fs::Permissions::from_mode(0o755)).map_err(|source| {
        crate::error::KimuraError::Io {
            context: format!("chmod {}", shim_path.display()),
            source,
        }
    })?;
    Ok(shim_path)
}

pub(super) fn support_bin_dir(root: &Path) -> PathBuf {
    root.join("bin")
}

fn should_exclude_inherited_launch_path(path: &Path) -> bool {
    let rendered = path.to_string_lossy();
    rendered.contains("/.local/share/mise/shims")
}

pub(super) fn inherited_launch_paths_without_mise_shims() -> Vec<PathBuf> {
    std::env::var_os("PATH")
        .map(|inherited| {
            std::env::split_paths(&inherited)
                .filter(|path| !should_exclude_inherited_launch_path(path))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

pub(super) fn configured_transport_proxy() -> Option<String> {
    std::env::var("KIMURA_CODEX_TRANSPORT_PROXY")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(super) fn configured_transport_no_proxy() -> Option<String> {
    std::env::var("KIMURA_CODEX_TRANSPORT_NO_PROXY")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}
