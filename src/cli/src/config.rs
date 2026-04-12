use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::error::{KimuraError, Result};
use crate::model::KimuraConfig;

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct TasksConfig {
    directory: String,
    template_directory: String,
    default_template: String,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct AuditorsConfig {
    default_profile: String,
    artifact_directory: String,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct ReviewersConfig {
    default_profile: String,
    artifact_directory: String,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct DefaultsConfig {
    canonical_refs: Vec<String>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct RepoConfig {
    trunk: String,
    rollup_base: String,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct EnforcementConfig {
    protected_paths: Vec<String>,
    ignored_paths: Vec<String>,
    poll_interval_ms: u64,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct RepoConfigFile {
    repo: RepoConfig,
    tasks: TasksConfig,
    reviewers: ReviewersConfig,
    auditors: AuditorsConfig,
    defaults: DefaultsConfig,
    enforcement: EnforcementConfig,
}

fn normalize_scope_entry(value: &str) -> String {
    let mut normalized = value.trim().replace('\\', "/");
    while normalized.starts_with("./") {
        normalized = normalized[2..].to_string();
    }
    normalized
}

pub fn normalize_scope(value: &str) -> String {
    normalize_scope_entry(value)
}

pub fn normalize_scope_entries(values: &[String]) -> Vec<String> {
    values
        .iter()
        .map(|value| normalize_scope_entry(value))
        .filter(|value| !value.is_empty())
        .collect()
}

fn ensure_ignored_scope(values: &mut Vec<String>, scope: &str) {
    if !values.iter().any(|value| value == scope) {
        values.push(scope.to_string());
    }
}

fn is_kimura_repo_root(path: &Path) -> bool {
    path.join(".kimura.toml").exists()
        && path.join(".kimura").join("tasks").is_dir()
        && path.join(".kimura").join("workspaces").is_dir()
}

pub fn find_repo_root() -> Result<PathBuf> {
    let mut current = std::env::current_dir().map_err(|source| KimuraError::Io {
        context: "reading current directory".to_string(),
        source,
    })?;
    loop {
        if is_kimura_repo_root(&current) {
            return Ok(current);
        }
        if !current.pop() {
            break;
        }
    }

    let output = Command::new("jj")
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
                if !is_kimura_repo_root(&candidate) {
                    continue;
                }
                if name.trim() == "default" {
                    return Ok(candidate);
                }
                if fallback.is_none() {
                    fallback = Some(candidate);
                }
            }
            if let Some(candidate) = fallback {
                return Ok(candidate);
            }
        }
    }

    Err(KimuraError::RepoRootNotFound)
}

pub fn load_repo_config(repo_root: &Path) -> Result<KimuraConfig> {
    let config_path = repo_config_path(repo_root);
    let raw = fs::read_to_string(&config_path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", config_path.display()),
        source,
    })?;
    let parsed: RepoConfigFile = toml::from_str(&raw).map_err(|source| KimuraError::TomlParse {
        path: config_path.clone(),
        source,
    })?;

    let mut ignored_paths = normalize_scope_entries(&parsed.enforcement.ignored_paths);
    ensure_ignored_scope(&mut ignored_paths, ".kimura/runtime/");
    let reviewer_profile = if !parsed.reviewers.default_profile.is_empty() {
        parsed.reviewers.default_profile
    } else if parsed.auditors.default_profile.is_empty() {
        "spark-reviewer".to_string()
    } else {
        parsed.auditors.default_profile
    };
    let artifact_directory = if !parsed.reviewers.artifact_directory.is_empty() {
        parsed.reviewers.artifact_directory
    } else if parsed.auditors.artifact_directory.is_empty() {
        ".kimura/reviews".to_string()
    } else {
        parsed.auditors.artifact_directory
    };

    Ok(KimuraConfig {
        tasks_directory: if parsed.tasks.directory.is_empty() {
            ".kimura/tasks".to_string()
        } else {
            parsed.tasks.directory
        },
        template_directory: if parsed.tasks.template_directory.is_empty() {
            ".kimura/templates".to_string()
        } else {
            parsed.tasks.template_directory
        },
        default_template: if parsed.tasks.default_template.is_empty() {
            ".kimura/templates/default.toml".to_string()
        } else {
            parsed.tasks.default_template
        },
        rollup_base: if parsed.repo.rollup_base.is_empty() {
            if parsed.repo.trunk.is_empty() {
                "main".to_string()
            } else {
                parsed.repo.trunk
            }
        } else {
            parsed.repo.rollup_base
        },
        protected_paths: normalize_scope_entries(&parsed.enforcement.protected_paths),
        ignored_paths,
        default_watch_poll_ms: if parsed.enforcement.poll_interval_ms == 0 {
            750
        } else {
            parsed.enforcement.poll_interval_ms
        },
        canonical_refs: parsed.defaults.canonical_refs,
        default_reviewer_profile: reviewer_profile,
        artifact_directory,
    })
}

fn repo_config_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura.toml")
}

fn load_repo_config_value(repo_root: &Path) -> Result<toml::Value> {
    let config_path = repo_config_path(repo_root);
    let raw = fs::read_to_string(&config_path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", config_path.display()),
        source,
    })?;
    toml::from_str::<toml::Value>(&raw).map_err(|source| KimuraError::TomlParse {
        path: config_path,
        source,
    })
}

fn write_repo_config_value(repo_root: &Path, value: &toml::Value) -> Result<()> {
    let config_path = repo_config_path(repo_root);
    let rendered = toml::to_string(value).map_err(|source| KimuraError::TomlSerialize {
        context: format!("repo config {}", config_path.display()),
        source,
    })?;
    fs::write(&config_path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", config_path.display()),
        source,
    })
}

fn dedupe_scope_entries(values: Vec<String>) -> Vec<String> {
    let mut deduped = Vec::new();
    for value in values {
        if !deduped.iter().any(|existing| existing == &value) {
            deduped.push(value);
        }
    }
    deduped
}

pub fn update_protected_scopes<F>(repo_root: &Path, update: F) -> Result<Vec<String>>
where
    F: FnOnce(&mut Vec<String>),
{
    let mut root = load_repo_config_value(repo_root)?;
    let root_table = root
        .as_table_mut()
        .ok_or_else(|| KimuraError::ConfigShape("root config is not a table".to_string()))?;
    let enforcement_value = root_table
        .entry("enforcement")
        .or_insert_with(|| toml::Value::Table(toml::map::Map::new()));
    let enforcement_table = enforcement_value
        .as_table_mut()
        .ok_or_else(|| KimuraError::ConfigShape("[enforcement] is not a table".to_string()))?;
    let protected_value = enforcement_table
        .entry("protected_paths")
        .or_insert_with(|| toml::Value::Array(Vec::new()));
    let protected_array = protected_value.as_array_mut().ok_or_else(|| {
        KimuraError::ConfigShape("[enforcement].protected_paths is not an array".to_string())
    })?;

    let existing = protected_array
        .iter()
        .filter_map(|value| value.as_str().map(ToOwned::to_owned))
        .collect::<Vec<_>>();
    let mut protected_paths = dedupe_scope_entries(normalize_scope_entries(&existing));
    update(&mut protected_paths);
    protected_paths = dedupe_scope_entries(normalize_scope_entries(&protected_paths));

    *protected_array = protected_paths
        .iter()
        .cloned()
        .map(toml::Value::String)
        .collect();

    write_repo_config_value(repo_root, &root)?;
    Ok(protected_paths)
}

#[cfg(test)]
mod tests {
    use super::load_repo_config;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn unique_temp_dir(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        path.push(format!("kimura-config-{name}-{nanos}-{counter}"));
        fs::create_dir_all(&path).expect("failed to create temp config directory");
        path
    }

    #[test]
    fn load_repo_config_parses_rollup_base() {
        let repo_root = unique_temp_dir("rollup-base");
        fs::write(
            repo_root.join(".kimura.toml"),
            r#"
version = 1

[repo]
trunk = "main"
rollup_base = "release/train"

[tasks]
directory = ".kimura/tasks"
template_directory = ".kimura/templates"
default_template = ".kimura/templates/default.toml"

[reviewers]
default_profile = "spark-reviewer"
artifact_directory = ".kimura/reviews"

[defaults]
canonical_refs = []

[enforcement]
protected_paths = []
ignored_paths = []
poll_interval_ms = 750
"#,
        )
        .expect("failed to write config");

        let config = load_repo_config(&repo_root).expect("config should load");
        assert_eq!(config.rollup_base, "release/train");
    }
}
