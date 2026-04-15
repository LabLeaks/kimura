/**
@module KIMURA.SUBSTRATE
Wraps JJ, Git, filesystem, XDG, and serialization details so higher layers depend on stable adapters instead of raw process and file-layout knowledge.
*/
// @implements KIMURA.SUBSTRATE
/**
@module KIMURA.SUBSTRATE.VCS
Encapsulates JJ and Git as substrate primitives so higher layers ask for repository operations and queries, not shell-command choreography.
*/
// @implements KIMURA.SUBSTRATE.VCS
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{CommandError, KimuraError, Result};

const CHANGE_PREFIXES: [&str; 6] = ["A ", "M ", "D ", "R ", "C ", "? "];

fn run_command(program: &str, args: &[&str]) -> Result<String> {
    let rendered_command = std::iter::once(program)
        .chain(args.iter().copied())
        .collect::<Vec<_>>()
        .join(" ");
    let output = Command::new(program)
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

fn run_command_in_dir(program: &str, args: &[&str], cwd: &Path) -> Result<String> {
    let rendered_command = std::iter::once(program)
        .chain(args.iter().copied())
        .collect::<Vec<_>>()
        .join(" ");
    let output = Command::new(program)
        .current_dir(cwd)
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

fn path_to_string(path: &Path) -> Result<String> {
    path.to_str()
        .map(ToOwned::to_owned)
        .ok_or_else(|| KimuraError::InvalidSigningKey(format!("non-utf8 path: {}", path.display())))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceInfo {
    pub name: String,
    pub root: PathBuf,
}

fn normalize_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn normalize_changed_path(path: &str) -> String {
    let mut normalized = path.trim().replace('\\', "/");
    while normalized.starts_with("./") {
        normalized = normalized[2..].to_string();
    }
    normalized
}

pub fn current_jj_change_id() -> Result<String> {
    run_command("jj", &["log", "-r", "@", "--no-graph", "-T", "change_id"])
}

pub fn current_jj_change_id_in(repo_root: &Path) -> Result<String> {
    run_command_in_dir(
        "jj",
        &["log", "-r", "@", "--no-graph", "-T", "change_id"],
        repo_root,
    )
}

pub fn jj_describe_change(repo_root: &Path, description: &str) -> Result<()> {
    if description.trim().is_empty() {
        return Ok(());
    }
    run_command_in_dir("jj", &["describe", "-m", description], repo_root).map(|_| ())
}

pub fn current_jj_commit_id_in(repo_root: &Path) -> Result<String> {
    run_command_in_dir(
        "jj",
        &["log", "-r", "@", "--no-graph", "-T", "commit_id"],
        repo_root,
    )
}

pub fn jj_new_change(
    repo_root: &Path,
    parent_revision: &str,
    description: Option<&str>,
) -> Result<()> {
    let mut args = vec!["new"];
    if let Some(description) = description {
        if !description.trim().is_empty() {
            args.push("-m");
            args.push(description);
        }
    }
    args.push(parent_revision);
    run_command_in_dir("jj", &args, repo_root).map(|_| ())
}

pub fn jj_edit_change(repo_root: &Path, revision: &str) -> Result<()> {
    run_command_in_dir("jj", &["edit", revision], repo_root).map(|_| ())
}

pub fn jj_restore_from_revision(repo_root: &Path, revision: &str) -> Result<()> {
    run_command_in_dir("jj", &["restore", "--from", revision], repo_root).map(|_| ())
}

pub fn jj_changed_paths(repo_root: &Path) -> Result<Vec<String>> {
    let output = run_command_in_dir("jj", &["status"], repo_root)?;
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

pub fn jj_restore_paths(repo_root: &Path, paths: &[String]) -> Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut args = vec!["restore"];
    args.extend(paths.iter().map(String::as_str));
    run_command_in_dir("jj", &args, repo_root).map(|_| ())
}

pub fn jj_workspace_add_from(source_cwd: &Path, destination: &Path, name: &str) -> Result<()> {
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    let destination_arg = path_to_string(destination)?;
    run_command_in_dir(
        "jj",
        &["workspace", "add", "--name", name, &destination_arg],
        source_cwd,
    )
    .map(|_| ())
}

pub fn jj_workspace_add(repo_root: &Path, destination: &Path, name: &str) -> Result<()> {
    jj_workspace_add_from(repo_root, destination, name)
}

pub fn jj_workspace_forget(repo_root: &Path, name: &str) -> Result<()> {
    run_command_in_dir("jj", &["workspace", "forget", name], repo_root).map(|_| ())
}

fn parse_duplicate_output(output: &str) -> Result<String> {
    let tokens: Vec<&str> = output.split_whitespace().collect();
    if tokens.len() >= 4 && tokens[0] == "Duplicated" && tokens[2] == "as" {
        return Ok(tokens[3].to_string());
    }
    Err(KimuraError::ConfigShape(format!(
        "unexpected `jj duplicate` output: {output}"
    )))
}

pub fn jj_duplicate_change(repo_root: &Path, revision: &str) -> Result<String> {
    let output = Command::new("jj")
        .current_dir(repo_root)
        .args(["duplicate", revision])
        .output()
        .map_err(|source| CommandError::Spawn {
            program: format!("jj duplicate {revision}"),
            source,
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(CommandError::Failed {
            program: format!("jj duplicate {revision}"),
            stderr: if stderr.is_empty() {
                format!(" (exit {})", output.status)
            } else {
                format!(": {stderr}")
            },
        }
        .into());
    }
    let rendered = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let fallback = String::from_utf8_lossy(&output.stderr).trim().to_string();
    parse_duplicate_output(if rendered.is_empty() {
        &fallback
    } else {
        &rendered
    })
}

pub fn jj_squash_into(repo_root: &Path, from_revision: &str, into_revision: &str) -> Result<()> {
    run_command_in_dir(
        "jj",
        &[
            "squash",
            "--from",
            from_revision,
            "--into",
            into_revision,
            "--use-destination-message",
        ],
        repo_root,
    )
    .map(|_| ())
}

pub fn current_git_commit() -> String {
    run_command("git", &["rev-parse", "--verify", "HEAD"]).unwrap_or_default()
}

pub fn current_workspace_name() -> String {
    if let Ok(value) = env::var("KIMURA_WORKSPACE_NAME") {
        if !value.trim().is_empty() {
            return value;
        }
    }

    let current_root = Command::new("jj").args(["workspace", "root"]).output();
    let listed = Command::new("jj")
        .args([
            "workspace",
            "list",
            "-T",
            "name ++ \"\\t\" ++ root ++ \"\\n\"",
        ])
        .output();
    if let (Ok(current_root), Ok(listed)) = (current_root, listed) {
        if current_root.status.success() && listed.status.success() {
            let current_root = normalize_path(Path::new(
                String::from_utf8_lossy(&current_root.stdout).trim(),
            ));
            for line in String::from_utf8_lossy(&listed.stdout).lines() {
                let Some((name, root)) = line.split_once('\t') else {
                    continue;
                };
                if normalize_path(Path::new(root.trim())) == current_root {
                    return name.trim().to_string();
                }
            }
        }
    }

    "default".to_string()
}

pub fn current_workspace_root() -> Option<PathBuf> {
    Command::new("jj")
        .args(["workspace", "root"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| normalize_path(Path::new(String::from_utf8_lossy(&output.stdout).trim())))
}

pub fn list_workspaces() -> Vec<WorkspaceInfo> {
    let output = Command::new("jj")
        .args([
            "workspace",
            "list",
            "-T",
            "name ++ \"\\t\" ++ root ++ \"\\n\"",
        ])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let (name, root) = line.split_once('\t')?;
            Some(WorkspaceInfo {
                name: name.trim().to_string(),
                root: normalize_path(Path::new(root.trim())),
            })
        })
        .collect()
}

pub fn workspace_root_for(repo_root: &Path, workspace_name: &str) -> Result<PathBuf> {
    if workspace_name == "default" {
        return Ok(repo_root.to_path_buf());
    }
    list_workspaces()
        .into_iter()
        .find(|workspace| workspace.name == workspace_name)
        .map(|workspace| workspace.root)
        .ok_or_else(|| {
            KimuraError::ConfigShape(format!(
                "workspace `{workspace_name}` is not available in this jj repo"
            ))
        })
}

pub fn detect_jj_root(start: &Path) -> Option<PathBuf> {
    run_command_in_dir("jj", &["root"], start)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
}

pub fn detect_git_root(start: &Path) -> Option<PathBuf> {
    run_command_in_dir("git", &["rev-parse", "--show-toplevel"], start)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
}

pub fn init_new_jj_repo(destination: &Path) -> Result<()> {
    let destination_arg = path_to_string(destination)?;
    run_command("jj", &["git", "init", &destination_arg]).map(|_| ())
}

pub fn init_new_git_repo(destination: &Path) -> Result<()> {
    let destination_arg = path_to_string(destination)?;
    run_command("git", &["init", &destination_arg]).map(|_| ())
}

pub fn adopt_git_repo(repo_root: &Path) -> Result<()> {
    let repo_root_arg = path_to_string(repo_root)?;
    run_command(
        "jj",
        &["git", "init", "--git-repo", &repo_root_arg, &repo_root_arg],
    )
    .map(|_| ())
}
