/**
@module KIMURA.DOMAIN.TEMPLATES
Owns task-template creation, resolution, listing, and editor/open behavior.
*/
// @fileimplements KIMURA.DOMAIN.TEMPLATES
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::KimuraConfig;

const EMPTY_TEMPLATE: &str = "# kimura task template\n\n# Reusable task defaults belong here.\n# Task ids, titles, status, and jj binding are set at task creation time.\n\ndescription = \"\"\nplanned_work = []\n\n[context]\nrefs = []\nguidance = []\n";

fn template_name_path(template_directory: &Path, name: &str) -> PathBuf {
    template_directory.join(format!("{name}.toml"))
}

pub fn template_directory_path(repo_root: &Path, config: &KimuraConfig) -> PathBuf {
    repo_root.join(&config.template_directory)
}

pub fn default_template_path(repo_root: &Path, config: &KimuraConfig) -> PathBuf {
    repo_root.join(&config.default_template)
}

pub fn ensure_template_directory(repo_root: &Path, config: &KimuraConfig) -> Result<PathBuf> {
    let path = template_directory_path(repo_root, config);
    fs::create_dir_all(&path).map_err(|source| KimuraError::Io {
        context: format!("creating {}", path.display()),
        source,
    })?;
    Ok(path)
}

pub fn resolve_template_ref(repo_root: &Path, config: &KimuraConfig, raw: &str) -> PathBuf {
    let candidate = PathBuf::from(raw);
    if candidate.is_absolute() {
        return candidate;
    }
    if raw.contains('/') || raw.ends_with(".toml") || raw.starts_with('.') {
        return repo_root.join(candidate);
    }
    template_name_path(&template_directory_path(repo_root, config), raw)
}

pub fn require_template_path(
    repo_root: &Path,
    config: &KimuraConfig,
    raw: &str,
) -> Result<PathBuf> {
    let path = resolve_template_ref(repo_root, config, raw);
    if path.exists() {
        Ok(path)
    } else {
        Err(TaskStateError::TemplateNotFound {
            template: raw.to_string(),
        }
        .into())
    }
}

pub fn list_templates(repo_root: &Path, config: &KimuraConfig) -> Result<Vec<(String, PathBuf)>> {
    let directory = ensure_template_directory(repo_root, config)?;
    let mut templates = Vec::new();
    let entries = fs::read_dir(&directory).map_err(|source| KimuraError::Io {
        context: format!("reading {}", directory.display()),
        source,
    })?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        templates.push((name.to_string(), path));
    }
    templates.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(templates)
}

pub fn create_template(
    repo_root: &Path,
    config: &KimuraConfig,
    name: &str,
    from: Option<&str>,
) -> Result<PathBuf> {
    let directory = ensure_template_directory(repo_root, config)?;
    let path = template_name_path(&directory, name);
    if path.exists() {
        return Err(KimuraError::TemplateAlreadyExists { path });
    }

    let source_path = match from {
        Some(value) => Some(require_template_path(repo_root, config, value)?),
        None => {
            let default_path = default_template_path(repo_root, config);
            if default_path.exists() && path != default_path {
                Some(default_path)
            } else {
                None
            }
        }
    };

    let contents = if let Some(source_path) = source_path {
        fs::read_to_string(&source_path).map_err(|source| KimuraError::Io {
            context: format!("reading {}", source_path.display()),
            source,
        })?
    } else {
        EMPTY_TEMPLATE.to_string()
    };

    fs::write(&path, contents).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    Ok(path)
}

pub fn open_in_editor(path: &Path) -> Result<()> {
    let editor = std::env::var("VISUAL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            std::env::var("EDITOR")
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .ok_or(KimuraError::EditorNotConfigured)?;
    let mut argv = shell_words::split(&editor)
        .map_err(|err| KimuraError::ConfigShape(format!("invalid VISUAL/EDITOR command: {err}")))?;
    if argv.is_empty() {
        return Err(KimuraError::EditorNotConfigured);
    }
    let program = argv.remove(0);
    let status = Command::new(&program)
        .args(argv)
        .arg(path)
        .status()
        .map_err(|source| crate::error::CommandError::Spawn {
            program: format!("{program} {}", path.display()),
            source,
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(crate::error::CommandError::Failed {
            program: format!("{program} {}", path.display()),
            stderr: format!(" (exit {status})"),
        }
        .into())
    }
}
