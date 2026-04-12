use std::fs;
use std::path::{Path, PathBuf};

use clap::ValueEnum;

use crate::error::{KimuraError, Result};
use crate::vcs::{
    adopt_git_repo, detect_git_root, detect_jj_root, init_new_git_repo, init_new_jj_repo,
};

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
    pub with_codex: bool,
    pub repo_id: Option<String>,
    pub vcs_mode: Option<InitVcsMode>,
}

#[derive(Debug, Clone)]
pub struct InitResult {
    pub repo_root: PathBuf,
    pub repo_id: String,
    pub profile: InitProfile,
    pub codex_scaffolded: bool,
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
        codex_scaffolded: options.with_codex,
        vcs_action,
    })
}

fn detect_existing_kimura_root(start: &Path) -> Option<PathBuf> {
    let current = start.canonicalize().unwrap_or_else(|_| start.to_path_buf());
    for candidate in current.as_path().ancestors() {
        if candidate.join(".kimura.toml").exists() {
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
        &repo_root.join(".kimura.toml"),
        &render_repo_config(repo_id, options.profile),
    )?;
    write_new_file(&kimura_dir.join("AGENTS.md"), KIMURA_README)?;
    write_new_file(&tasks_dir.join(".gitkeep"), "")?;
    write_new_file(&templates_dir.join("default.toml"), DEFAULT_TEMPLATE)?;
    write_new_file(&reviews_dir.join(".gitkeep"), "")?;
    write_new_file(&workspaces_dir.join(".gitkeep"), "")?;

    ensure_gitignore_entries(repo_root)?;

    if options.with_codex {
        scaffold_codex(repo_root)?;
        scaffold_local_marketplace(repo_root, options.profile)?;
    }

    if options.profile == InitProfile::Testbed {
        scaffold_testbed_example(repo_root)?;
    }

    Ok(())
}

fn render_repo_config(repo_id: &str, profile: InitProfile) -> String {
    let (protected_paths, ignored_paths, canonical_refs) = match profile {
        InitProfile::Adopter => (
            Vec::<&str>::new(),
            vec![
                ".kimura/workspaces/",
                ".kimura/runtime/",
                ".tmp/",
                "node_modules/",
                "playwright-report/",
                "test-results/",
            ],
            vec!["contracts/", "design/executable-reference/"],
        ),
        InitProfile::Testbed => (
            Vec::<&str>::new(),
            vec![
                ".kimura/workspaces/",
                ".kimura/runtime/",
                ".tmp/",
                "scratch/",
                "node_modules/",
                "playwright-report/",
                "test-results/",
            ],
            vec![],
        ),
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
        "protected_paths = [".to_string(),
    ];
    for path in protected_paths {
        lines.push(format!("  {:?},", path));
    }
    lines.push("]".to_string());
    lines.push("ignored_paths = [".to_string());
    for path in ignored_paths {
        lines.push(format!("  {:?},", path));
    }
    lines.push("]".to_string());
    lines.extend([
        String::new(),
        "[reviewers]".to_string(),
        "default_profile = \"spark-reviewer\"".to_string(),
        "artifact_directory = \".kimura/reviews\"".to_string(),
        String::new(),
        "[defaults]".to_string(),
        "canonical_refs = [".to_string(),
    ]);
    for path in canonical_refs {
        lines.push(format!("  {:?},", path));
    }
    lines.push("]".to_string());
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

fn scaffold_codex(repo_root: &Path) -> Result<()> {
    let codex_dir = repo_root.join(".codex");
    let repo_plugins_dir = repo_root.join("plugins");
    fs::create_dir_all(&repo_plugins_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", repo_plugins_dir.display()),
        source,
    })?;
    write_new_file(&codex_dir.join("config.toml"), CODEX_CONFIG)?;
    write_new_file(&repo_plugins_dir.join("AGENTS.md"), REPO_PLUGINS_README)?;
    write_new_file(
        &codex_dir.join("hooks.kimura.example.json"),
        CODEX_HOOKS_EXAMPLE,
    )?;
    Ok(())
}

fn scaffold_local_marketplace(repo_root: &Path, profile: InitProfile) -> Result<()> {
    let agents_plugins_dir = repo_root.join(".agents").join("plugins");
    fs::create_dir_all(&agents_plugins_dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", agents_plugins_dir.display()),
        source,
    })?;
    let installation_policy = match profile {
        InitProfile::Adopter => "AVAILABLE",
        InitProfile::Testbed => "INSTALLED_BY_DEFAULT",
    };
    let marketplace = format!(
        "{{\n  \"name\": \"{repo_name}-local\",\n  \"interface\": {{\n    \"displayName\": \"{display_name}\"\n  }},\n  \"plugins\": [\n    {{\n      \"name\": \"kimura\",\n      \"source\": {{\n        \"source\": \"local\",\n        \"path\": \"./plugins/kimura\"\n      }},\n      \"policy\": {{\n        \"installation\": \"{installation_policy}\",\n        \"authentication\": \"ON_INSTALL\"\n      }},\n      \"category\": \"Productivity\"\n    }}\n  ]\n}}\n",
        repo_name = infer_repo_id(repo_root),
        display_name = infer_marketplace_display_name(repo_root),
        installation_policy = installation_policy,
    );
    write_new_file(&agents_plugins_dir.join("marketplace.json"), &marketplace)?;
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
        return Ok(());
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

fn infer_marketplace_display_name(repo_root: &Path) -> String {
    let repo_id = infer_repo_id(repo_root);
    let mut display = String::new();
    let mut capitalize = true;
    for ch in repo_id.chars() {
        if ch == '-' || ch == '_' {
            display.push(' ');
            capitalize = true;
            continue;
        }
        if capitalize {
            display.extend(ch.to_uppercase());
            capitalize = false;
        } else {
            display.push(ch);
        }
    }
    format!("{display} Local Plugins")
}

const KIMURA_README: &str = "# .kimura\n\nVersioned repo artifacts:\n- tasks/\n- templates/\n- reviews/\n\nRepo-local operational state:\n- workspaces/\n- runtime/\n\nUser-local sensitive state lives outside the repo under the XDG kimura state root.\n";

const DEFAULT_TEMPLATE: &str = "# Default kimura task template\n\n# Reusable task defaults belong here.\n# Task ids, titles, status, and jj binding are set at task creation time.\n\ndescription = \"\"\nplanned_work = []\n\n[context]\nrefs = []\nguidance = []\n";

const CODEX_CONFIG: &str = "[features]\ncodex_hooks = true\n";

const REPO_PLUGINS_README: &str = "# Repo Plugins\n\nInstall or symlink the `kimura` plugin bundle into this directory.\n\nCanonical local plugin path:\n- `./plugins/kimura/`\n";

const CODEX_HOOKS_EXAMPLE: &str = "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"mise exec -- python3 ./plugins/kimura/scripts/stop_guard.py\"\n          }\n        ]\n      }\n    ]\n  }\n}\n";

const TESTBED_REPO_README: &str = "# kimura-testbed\n\nLow-risk operational testbed for `kimura` and `kimura-codex`.\n\nUse this repo to rehearse:\n- live Codex hook activation\n- stop-guard success and failure paths\n- task create/start/close flows\n- check/review/signoff close flows\n";

const TESTBED_PROTECTED_README: &str = "# protected demo surface\n\nEditing this path outside an active `kimura` task should be reverted by the stop guard.\n";

const TESTBED_SCRATCH_README: &str = "# unprotected scratch surface\n\nEditing this path outside an active `kimura` task should be allowed by normal `jj` flow.\n";
