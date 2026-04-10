use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Result, TjjError, UsageError};
use crate::vcs::{
    adopt_git_repo, detect_git_root, detect_jj_root, init_new_git_repo, init_new_jj_repo,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitProfile {
    Adopter,
    Testbed,
}

impl InitProfile {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "adopter" => Ok(Self::Adopter),
            "testbed" => Ok(Self::Testbed),
            other => Err(UsageError::InvalidInitProfile {
                value: other.to_string(),
            }
            .into()),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Adopter => "adopter",
            Self::Testbed => "testbed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitVcsMode {
    Git,
    Jj,
}

impl InitVcsMode {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "git" => Ok(Self::Git),
            "jj" => Ok(Self::Jj),
            other => Err(UsageError::InvalidInitVcs {
                value: other.to_string(),
            }
            .into()),
        }
    }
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

pub fn parse_init_args(args: &[String]) -> Result<InitOptions> {
    let mut profile = InitProfile::Adopter;
    let mut with_codex = false;
    let mut repo_id: Option<String> = None;
    let mut vcs_mode: Option<InitVcsMode> = None;

    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--codex" => {
                with_codex = true;
                idx += 1;
            }
            "--profile" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue { flag: "--profile" }.into());
                };
                profile = InitProfile::parse(value)?;
                idx += 2;
            }
            flag if flag.starts_with("--profile=") => {
                let value = flag.trim_start_matches("--profile=");
                profile = InitProfile::parse(value)?;
                idx += 1;
            }
            "--repo-id" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue { flag: "--repo-id" }.into());
                };
                repo_id = Some(value.clone());
                idx += 2;
            }
            flag if flag.starts_with("--repo-id=") => {
                let value = flag.trim_start_matches("--repo-id=");
                repo_id = Some(value.to_string());
                idx += 1;
            }
            "--vcs" => {
                let Some(value) = args.get(idx + 1) else {
                    return Err(UsageError::MissingFlagValue { flag: "--vcs" }.into());
                };
                vcs_mode = Some(InitVcsMode::parse(value)?);
                idx += 2;
            }
            flag if flag.starts_with("--vcs=") => {
                let value = flag.trim_start_matches("--vcs=");
                vcs_mode = Some(InitVcsMode::parse(value)?);
                idx += 1;
            }
            other if other.starts_with('-') => {
                return Err(UsageError::InvalidInitFlag {
                    flag: other.to_string(),
                }
                .into());
            }
            _ => {
                return Err(UsageError::InitDoesNotAcceptPositionalArguments.into());
            }
        }
    }

    Ok(InitOptions {
        profile,
        with_codex,
        repo_id,
        vcs_mode,
    })
}

pub fn run_init(start_dir: &Path, options: &InitOptions) -> Result<InitResult> {
    if let Some(path) = detect_existing_tjj_root(start_dir) {
        return Err(TjjError::RepoAlreadyInitialized { path });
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

fn detect_existing_tjj_root(start: &Path) -> Option<PathBuf> {
    let current = start.canonicalize().unwrap_or_else(|_| start.to_path_buf());
    for candidate in current.as_path().ancestors() {
        if candidate.join(".tjj.toml").exists() {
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
        None => Err(TjjError::InitRepoNotDetected { path: cwd }),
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
    let tjj_dir = repo_root.join(".tjj");
    let tasks_dir = tjj_dir.join("tasks");
    let templates_dir = tjj_dir.join("templates");
    let audits_dir = tjj_dir.join("audits");
    let workspaces_dir = tjj_dir.join("workspaces");

    fs::create_dir_all(&tasks_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", tasks_dir.display()),
        source,
    })?;
    fs::create_dir_all(&templates_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", templates_dir.display()),
        source,
    })?;
    fs::create_dir_all(&audits_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", audits_dir.display()),
        source,
    })?;
    fs::create_dir_all(&workspaces_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", workspaces_dir.display()),
        source,
    })?;

    write_new_file(
        &repo_root.join(".tjj.toml"),
        &render_repo_config(repo_id, options.profile),
    )?;
    write_new_file(&tjj_dir.join("README.md"), TJJ_README)?;
    write_new_file(&tasks_dir.join(".gitkeep"), "")?;
    write_new_file(&templates_dir.join("default.toml"), DEFAULT_TEMPLATE)?;
    write_new_file(&audits_dir.join(".gitkeep"), "")?;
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
    let (protected_paths, ignored_paths, canonical_refs, require_audited_signoff) = match profile {
        InitProfile::Adopter => (
            Vec::<&str>::new(),
            vec![
                ".tjj/workspaces/",
                ".tjj-secret",
                ".tmp/",
                "node_modules/",
                "playwright-report/",
                "test-results/",
            ],
            vec!["contracts/", "design/executable-reference/"],
            true,
        ),
        InitProfile::Testbed => (
            Vec::<&str>::new(),
            vec![
                ".tjj/workspaces/",
                ".tjj-secret",
                ".tmp/",
                "scratch/",
                "node_modules/",
                "playwright-report/",
                "test-results/",
            ],
            vec![],
            false,
        ),
    };

    let mut lines = vec![
        "version = 1".to_string(),
        String::new(),
        "[repo]".to_string(),
        format!("id = {:?}", repo_id),
        "trunk = \"main\"".to_string(),
        String::new(),
        "[jj]".to_string(),
        "use_workspaces_for_parallel = true".to_string(),
        "bookmark_prefix = \"task/\"".to_string(),
        String::new(),
        "[tasks]".to_string(),
        "directory = \".tjj/tasks\"".to_string(),
        "template_directory = \".tjj/templates\"".to_string(),
        "default_template = \".tjj/templates/default.toml\"".to_string(),
        String::new(),
        "[acceptance]".to_string(),
        "require_programmatic_before_close = true".to_string(),
        format!(
            "require_audited_signoff_before_close = {}",
            if require_audited_signoff {
                "true"
            } else {
                "false"
            }
        ),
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
        "[auditors]".to_string(),
        "default_profile = \"spark-auditor\"".to_string(),
        "artifact_directory = \".tjj/audits\"".to_string(),
        "secret_path = \".tjj-secret\"".to_string(),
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
        fs::read_to_string(&path).map_err(|source| TjjError::Io {
            context: format!("reading {}", path.display()),
            source,
        })?
    } else {
        String::new()
    };

    let entries = [
        ".tjj/workspaces/",
        ".tjj-secret",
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

    fs::write(&path, existing).map_err(|source| TjjError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    Ok(())
}

fn scaffold_codex(repo_root: &Path) -> Result<()> {
    let codex_dir = repo_root.join(".codex");
    let repo_plugins_dir = repo_root.join("plugins");
    fs::create_dir_all(&repo_plugins_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", repo_plugins_dir.display()),
        source,
    })?;
    write_new_file(&codex_dir.join("config.toml"), CODEX_CONFIG)?;
    write_new_file(&repo_plugins_dir.join("README.md"), REPO_PLUGINS_README)?;
    write_new_file(
        &codex_dir.join("hooks.tjj.example.json"),
        CODEX_HOOKS_EXAMPLE,
    )?;
    Ok(())
}

fn scaffold_local_marketplace(repo_root: &Path, profile: InitProfile) -> Result<()> {
    let agents_plugins_dir = repo_root.join(".agents").join("plugins");
    fs::create_dir_all(&agents_plugins_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", agents_plugins_dir.display()),
        source,
    })?;
    let installation_policy = match profile {
        InitProfile::Adopter => "AVAILABLE",
        InitProfile::Testbed => "INSTALLED_BY_DEFAULT",
    };
    let marketplace = format!(
        "{{\n  \"name\": \"{repo_name}-local\",\n  \"interface\": {{\n    \"displayName\": \"{display_name}\"\n  }},\n  \"plugins\": [\n    {{\n      \"name\": \"tjj\",\n      \"source\": {{\n        \"source\": \"local\",\n        \"path\": \"./plugins/tjj\"\n      }},\n      \"policy\": {{\n        \"installation\": \"{installation_policy}\",\n        \"authentication\": \"ON_INSTALL\"\n      }},\n      \"category\": \"Productivity\"\n    }}\n  ]\n}}\n",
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
    fs::create_dir_all(&apps_demo_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", apps_demo_dir.display()),
        source,
    })?;
    fs::create_dir_all(&scratch_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", scratch_dir.display()),
        source,
    })?;
    write_new_file(&repo_root.join("README.md"), TESTBED_REPO_README)?;
    write_new_file(&apps_demo_dir.join("README.md"), TESTBED_PROTECTED_README)?;
    write_new_file(&scratch_dir.join("README.md"), TESTBED_SCRATCH_README)?;
    Ok(())
}

fn write_new_file(path: &Path, contents: &str) -> Result<()> {
    if path.exists() {
        return Ok(());
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| TjjError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }

    fs::write(path, contents).map_err(|source| TjjError::Io {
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

const TJJ_README: &str = "# .tjj\n\nVersioned repo artifacts:\n- tasks/\n- templates/\n- audits/\n\nLocal-only state:\n- workspaces/\n- runtime/\n- .tjj-secret\n";

const DEFAULT_TEMPLATE: &str = "# Default tjj task template\n\n# Reusable task defaults belong here.\n# Task ids, titles, status, and jj binding are set at task creation time.\n\ndescription = \"\"\nplanned_work = []\n\n[context]\nrefs = []\nguidance = []\n";

const CODEX_CONFIG: &str = "[features]\ncodex_hooks = true\n";

const REPO_PLUGINS_README: &str = "# Repo Plugins\n\nInstall or symlink the `tjj` plugin bundle into this directory.\n\nCanonical local plugin path:\n- `./plugins/tjj/`\n";

const CODEX_HOOKS_EXAMPLE: &str = "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"mise exec -- python3 ./plugins/tjj/scripts/stop_guard.py\"\n          }\n        ]\n      }\n    ]\n  }\n}\n";

const TESTBED_REPO_README: &str = "# tjj-testbed\n\nLow-risk operational testbed for `tjj` and `tjj-codex`.\n\nUse this repo to rehearse:\n- live Codex hook activation\n- stop-guard success and failure paths\n- task create/start/close flows\n- audited close flows\n";

const TESTBED_PROTECTED_README: &str = "# protected demo surface\n\nEditing this path outside an active `tjj` task should be reverted by the stop guard.\n";

const TESTBED_SCRATCH_README: &str = "# unprotected scratch surface\n\nEditing this path outside an active `tjj` task should be allowed by normal `jj` flow.\n";
