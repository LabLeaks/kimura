/**
@module KIMURA.DOMAIN.INIT
Owns repo initialization and JJ/Git adoption planning for new and existing repositories.
*/
// @fileimplements KIMURA.DOMAIN.INIT
use std::fs;
use std::path::{Path, PathBuf};

use clap::ValueEnum;

use crate::error::{KimuraError, Result};
use crate::vcs::{adopt_git_repo, init_new_git_repo, init_new_jj_repo};
use crate::workspace_discovery::{detect_git_root, detect_jj_root};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum InitProfile {
    Adopter,
    Testbed,
}

impl InitProfile {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Adopter => "adopter",
            Self::Testbed => "testbed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum InitVcsMode {
    Git,
    Jj,
}

#[derive(Debug, Clone)]
pub struct InitOptions {
    pub profile: InitProfile,
    pub repo_id: Option<String>,
    pub vcs_mode: Option<InitVcsMode>,
}

#[derive(Debug, Clone)]
pub struct InitResult {
    pub repo_root: PathBuf,
    pub repo_id: String,
    pub profile: InitProfile,
    pub vcs_action: String,
}

pub fn run_init(start_dir: &Path, options: &InitOptions) -> Result<InitResult> {
    if let Some(path) = detect_existing_kimura_root(start_dir) {
        return Err(KimuraError::RepoAlreadyInitialized { path });
    }

    let (repo_root, vcs_action) = resolve_repo_root(start_dir, options)?;
    let repo_id = options
        .repo_id
        .clone()
        .unwrap_or_else(|| infer_repo_id(&repo_root));

    scaffold_repo(&repo_root, &repo_id, options)?;

    Ok(InitResult {
        repo_root,
        repo_id,
        profile: options.profile,
        vcs_action,
    })
}

fn detect_existing_kimura_root(start: &Path) -> Option<PathBuf> {
    let current = start.canonicalize().unwrap_or_else(|_| start.to_path_buf());
    for candidate in current.as_path().ancestors() {
        if candidate.join("kimura.toml").exists() {
            return Some(candidate.to_path_buf());
        }
    }
    None
}

fn resolve_repo_root(start_dir: &Path, options: &InitOptions) -> Result<(PathBuf, String)> {
    if let Some(root) = detect_jj_root(start_dir) {
        return Ok((root, "using existing jj repo".to_string()));
    }

    if let Some(root) = detect_git_root(start_dir) {
        adopt_git_repo(&root)?;
        return Ok((
            root,
            "adopted existing git repo into colocated jj".to_string(),
        ));
    }

    let cwd = start_dir
        .canonicalize()
        .unwrap_or_else(|_| start_dir.to_path_buf());
    match options.vcs_mode {
        Some(InitVcsMode::Jj) => {
            init_new_jj_repo(&cwd)?;
            Ok((cwd, "created new colocated jj repo".to_string()))
        }
        Some(InitVcsMode::Git) => {
            init_new_git_repo(&cwd)?;
            adopt_git_repo(&cwd)?;
            Ok((
                cwd,
                "created new git repo and adopted it into colocated jj".to_string(),
            ))
        }
        None => Err(KimuraError::InitRepoNotDetected { path: cwd }),
    }
}

fn infer_repo_id(repo_root: &Path) -> String {
    repo_root
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("repo")
        .to_string()
}

fn scaffold_repo(repo_root: &Path, repo_id: &str, options: &InitOptions) -> Result<()> {
    let kimura_dir = repo_root.join(".kimura");
    let tasks_dir = kimura_dir.join("tasks");
    let templates_dir = kimura_dir.join("templates");
    let reviews_dir = kimura_dir.join("reviews");
    let workspaces_dir = kimura_dir.join("workspaces");

    fs::create_dir_all(&tasks_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", tasks_dir.display()),
        source,
    })?;
    fs::create_dir_all(&templates_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", templates_dir.display()),
        source,
    })?;
    fs::create_dir_all(&reviews_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", reviews_dir.display()),
        source,
    })?;
    fs::create_dir_all(&workspaces_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", workspaces_dir.display()),
        source,
    })?;

    write_new_file(
        &repo_root.join("kimura.toml"),
        &render_repo_config(repo_id, options.profile),
    )?;
    write_new_file(&kimura_dir.join("AGENTS.md"), KIMURA_README)?;
    write_new_file(&tasks_dir.join(".gitkeep"), "")?;
    write_new_file(&templates_dir.join("default.toml"), DEFAULT_TEMPLATE)?;
    write_new_file(&reviews_dir.join(".gitkeep"), "")?;
    write_new_file(&workspaces_dir.join(".gitkeep"), "")?;

    ensure_gitignore_entries(repo_root)?;

    if options.profile == InitProfile::Testbed {
        scaffold_testbed_example(repo_root)?;
    }

    Ok(())
}

fn render_repo_config(repo_id: &str, profile: InitProfile) -> String {
    let canonical_refs: Vec<&str> = match profile {
        InitProfile::Adopter => vec![],
        InitProfile::Testbed => vec![],
    };

    let mut lines = vec![
        "version = 1".to_string(),
        String::new(),
        "[repo]".to_string(),
        format!("id = {:?}", repo_id),
        "trunk = \"main\"".to_string(),
        "rollup_base = \"main\"".to_string(),
        String::new(),
        "[jj]".to_string(),
        "use_workspaces_for_parallel = true".to_string(),
        String::new(),
        "[tasks]".to_string(),
        "directory = \".kimura/tasks\"".to_string(),
        "template_directory = \".kimura/templates\"".to_string(),
        "default_template = \".kimura/templates/default.toml\"".to_string(),
        String::new(),
        "[enforcement]".to_string(),
        "poll_interval_ms = 750".to_string(),
        String::new(),
        "[reviewers]".to_string(),
        "default_profile = \"spark-reviewer\"".to_string(),
        "artifact_directory = \".kimura/reviews\"".to_string(),
        String::new(),
        "[defaults]".to_string(),
        "canonical_refs = [".to_string(),
    ];
    for path in canonical_refs {
        lines.push(format!("  {:?},", path));
    }
    lines.push("]".to_string());
    lines.push("work_preset = \"\"".to_string());
    lines.push("review_preset = \"\"".to_string());
    lines.push("work_task_environment_policy = \"\"".to_string());
    lines.push("review_task_environment_policy = \"\"".to_string());
    lines.push(String::new());
    lines.push("# [task_environments.same-machine-base]".to_string());
    lines.push(
        "# capability_classes = [\"task-metadata\", \"task-topology\", \"task-runtime\", \"repo-vcs-runtime\"]"
            .to_string(),
    );
    lines.push(String::new());
    lines.push("# [task_environments.same-machine-toolchain]".to_string());
    lines.push(
        "# capability_classes = [\"task-metadata\", \"task-topology\", \"task-runtime\", \"repo-vcs-runtime\", \"host-toolchain\", \"host-os-temp\"]"
            .to_string(),
    );
    lines.push(String::new());
    lines.push("# [task_environments.privileged-review]".to_string());
    lines.push(
        "# capability_classes = [\"task-metadata\", \"task-runtime\", \"review-artifacts\", \"review-signing\"]"
            .to_string(),
    );
    lines.push(String::new());
    lines.join("\n")
}

fn ensure_gitignore_entries(repo_root: &Path) -> Result<()> {
    let path = repo_root.join(".gitignore");
    let mut existing = if path.exists() {
        fs::read_to_string(&path).map_err(|source| KimuraError::Io {
            context: format!("reading {}", path.display()),
            source,
        })?
    } else {
        String::new()
    };

    let entries = [
        ".kimura-workspaces/",
        ".kimura/workspaces/",
        ".kimura/runtime/",
        ".tmp/",
        "node_modules/",
        "playwright-report/",
        "test-results/",
    ];
    let missing = entries
        .iter()
        .filter(|entry| !existing.lines().any(|line| line.trim() == **entry))
        .copied()
        .collect::<Vec<_>>();
    if missing.is_empty() {
        return Ok(());
    }

    if !existing.is_empty() && !existing.ends_with('\n') {
        existing.push('\n');
    }
    for entry in missing {
        existing.push_str(entry);
        existing.push('\n');
    }

    fs::write(&path, existing).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    Ok(())
}

fn scaffold_testbed_example(repo_root: &Path) -> Result<()> {
    let apps_demo_dir = repo_root.join("apps").join("demo");
    let scratch_dir = repo_root.join("scratch");
    fs::create_dir_all(&apps_demo_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", apps_demo_dir.display()),
        source,
    })?;
    fs::create_dir_all(&scratch_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", scratch_dir.display()),
        source,
    })?;
    write_new_file(&repo_root.join("README.md"), TESTBED_REPO_README)?;
    write_new_file(&apps_demo_dir.join("AGENTS.md"), TESTBED_PROTECTED_README)?;
    write_new_file(&scratch_dir.join("AGENTS.md"), TESTBED_SCRATCH_README)?;
    Ok(())
}

fn write_new_file(path: &Path, contents: &str) -> Result<()> {
    if path.exists() {
        if path.is_file() {
            return Ok(());
        }
        return Err(KimuraError::ConfigShape(format!(
            "refusing to overwrite existing non-file path: {}",
            path.display()
        )));
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }

    fs::write(path, contents).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    Ok(())
}

const KIMURA_README: &str = "# .kimura\n\nVersioned repo artifacts:\n- tasks/\n- templates/\n- reviews/\n\nRepo-local operational state:\n- workspaces/\n- runtime/\n\nUser-local sensitive state lives outside the repo under the XDG kimura state root.\n";

const DEFAULT_TEMPLATE: &str = "# Default kimura task template\n\n# Reusable task defaults belong here.\n# Task ids, titles, status, jj binding, and contract freeze state are set by kimura.\n# Optional launchers can be configured here or in kimura.toml defaults.\n# Policy references must point at names defined under [task_environments.<name>] in kimura.toml.\n#\n# [work]\n# preset = \"shell\"\n# task_environment_policy = \"same-machine-base\"\n#\n# [review]\n# preset = \"editor\"\n# task_environment_policy = \"privileged-review\"\n\ndescription = \"\"\nplanned_work = []\n\n[context]\nrefs = []\nguidance = []\n";

const TESTBED_REPO_README: &str = "# kimura-testbed\n\nLow-risk operational testbed for `kimura`.\n\nUse this repo to rehearse:\n- task create/start/close flows\n- check/accept close flows\n- task-workspace recovery and enforcement flows\n";

const TESTBED_PROTECTED_README: &str = "# protected demo surface\n\nEditing this path outside an active `kimura` task should be reverted by the stop guard.\n";

const TESTBED_SCRATCH_README: &str = "# unprotected scratch surface\n\nEditing this path outside an active `kimura` task should be allowed by normal `jj` flow.\n";
