use std::collections::BTreeMap;
/**
@module KIMURA.SUBSTRATE.REPO_CONFIG
Parses repo-local kimura configuration and discovers the effective kimura repo root.
*/
// @fileimplements KIMURA.SUBSTRATE.REPO_CONFIG
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{KimuraError, Result};
use crate::model::{KimuraConfig, TaskEnvironmentPolicy};
use crate::workspace_discovery::list_workspaces;

const CANONICAL_REPO_CONFIG_BASENAME: &str = "kimura.toml";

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
    work_preset: String,
    review_preset: String,
    work_task_environment_policy: String,
    review_task_environment_policy: String,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct TaskEnvironmentPolicyConfig {
    capability_classes: Vec<String>,
    read_only_paths: Vec<String>,
    writable_paths: Vec<String>,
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
    task_environments: BTreeMap<String, TaskEnvironmentPolicyConfig>,
    enforcement: EnforcementConfig,
}

fn is_kimura_repo_root(path: &Path) -> bool {
    repo_config_exists(path)
        && path.join(".kimura").join("tasks").is_dir()
        && path.join(".kimura").join("workspaces").is_dir()
}

fn repo_config_exists(repo_root: &Path) -> bool {
    repo_root.join(CANONICAL_REPO_CONFIG_BASENAME).exists()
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

    let mut fallback = None;
    for workspace in list_workspaces() {
        if !is_kimura_repo_root(&workspace.root) {
            continue;
        }
        if workspace.name == "default" {
            return Ok(workspace.root);
        }
        if fallback.is_none() {
            fallback = Some(workspace.root);
        }
    }
    if let Some(candidate) = fallback {
        return Ok(candidate);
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
        default_work_preset: parsed.defaults.work_preset,
        default_review_preset: parsed.defaults.review_preset,
        default_work_task_environment_policy: parsed.defaults.work_task_environment_policy,
        default_review_task_environment_policy: parsed.defaults.review_task_environment_policy,
        task_environment_policies: parsed
            .task_environments
            .into_iter()
            .map(|(name, policy)| {
                (
                    name,
                    TaskEnvironmentPolicy {
                        capability_classes: policy.capability_classes,
                        read_only_paths: policy.read_only_paths,
                        writable_paths: policy.writable_paths,
                    },
                )
            })
            .collect(),
        rollup_base: if parsed.repo.rollup_base.is_empty() {
            if parsed.repo.trunk.is_empty() {
                "main".to_string()
            } else {
                parsed.repo.trunk
            }
        } else {
            parsed.repo.rollup_base
        },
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

pub(crate) fn repo_config_path(repo_root: &Path) -> PathBuf {
    repo_root.join(CANONICAL_REPO_CONFIG_BASENAME)
}

#[cfg(test)]
mod tests {
    use super::{load_repo_config, repo_config_path};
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
            repo_config_path(&repo_root),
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
work_preset = ""
review_preset = ""
work_task_environment_policy = ""
review_task_environment_policy = ""

[enforcement]
poll_interval_ms = 750
"#,
        )
        .expect("failed to write config");

        let config = load_repo_config(&repo_root).expect("config should load");
        assert_eq!(config.rollup_base, "release/train");
    }

    #[test]
    fn load_repo_config_parses_launch_defaults() {
        let repo_root = unique_temp_dir("launch-defaults");
        fs::write(
            repo_config_path(&repo_root),
            r#"
version = 1

[repo]
trunk = "main"
rollup_base = "main"

[tasks]
directory = ".kimura/tasks"
template_directory = ".kimura/templates"
default_template = ".kimura/templates/default.toml"

[reviewers]
default_profile = "spark-reviewer"
artifact_directory = ".kimura/reviews"

[defaults]
canonical_refs = []
work_preset = "shell"
review_preset = "codex-review"
work_task_environment_policy = "same-machine-work"
review_task_environment_policy = "privileged-review"

[enforcement]
poll_interval_ms = 750
"#,
        )
        .expect("failed to write config");

        let config = load_repo_config(&repo_root).expect("config should load");
        assert_eq!(config.default_work_preset, "shell");
        assert_eq!(config.default_review_preset, "codex-review");
        assert_eq!(
            config.default_work_task_environment_policy,
            "same-machine-work"
        );
        assert_eq!(
            config.default_review_task_environment_policy,
            "privileged-review"
        );
    }

    // @verifies TASK_LAUNCH.CONFIG.REPO_CONFIG_CAN_DEFINE_NAMED_TASK_ENVIRONMENT_POLICIES
    #[test]
    fn load_repo_config_parses_task_environment_policies() {
        let repo_root = unique_temp_dir("task-environment-policies");
        fs::write(
            repo_config_path(&repo_root),
            r#"
version = 1

[repo]
trunk = "main"
rollup_base = "main"

[tasks]
directory = ".kimura/tasks"
template_directory = ".kimura/templates"
default_template = ".kimura/templates/default.toml"

[reviewers]
default_profile = "spark-reviewer"
artifact_directory = ".kimura/reviews"

[defaults]
canonical_refs = []
work_preset = ""
review_preset = ""
work_task_environment_policy = ""
review_task_environment_policy = ""

[task_environments.same-machine-work]
capability_classes = ["task-metadata", "task-topology", "task-runtime", "repo-vcs-runtime", "host-toolchain"]
read_only_paths = []
writable_paths = ["/tmp/kimura-side-output"]

[task_environments.privileged-review]
capability_classes = ["task-metadata", "task-runtime", "review-artifacts", "review-signing"]
read_only_paths = ["/tmp/kimura-side-output"]
writable_paths = []

[enforcement]
poll_interval_ms = 750
"#,
        )
        .expect("failed to write config");

        let config = load_repo_config(&repo_root).expect("config should load");
        assert_eq!(
            config
                .task_environment_policies
                .get("same-machine-work")
                .expect("same-machine-work policy")
                .capability_classes,
            vec![
                "task-metadata".to_string(),
                "task-topology".to_string(),
                "task-runtime".to_string(),
                "repo-vcs-runtime".to_string(),
                "host-toolchain".to_string(),
            ]
        );
        assert_eq!(
            config
                .task_environment_policies
                .get("same-machine-work")
                .expect("same-machine-work policy")
                .writable_paths,
            vec!["/tmp/kimura-side-output".to_string()]
        );
        assert_eq!(
            config
                .task_environment_policies
                .get("privileged-review")
                .expect("privileged-review policy")
                .capability_classes,
            vec![
                "task-metadata".to_string(),
                "task-runtime".to_string(),
                "review-artifacts".to_string(),
                "review-signing".to_string(),
            ]
        );
        assert_eq!(
            config
                .task_environment_policies
                .get("privileged-review")
                .expect("privileged-review policy")
                .read_only_paths,
            vec!["/tmp/kimura-side-output".to_string()]
        );
    }
}
