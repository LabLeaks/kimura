use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{CommandError, Result, TjjError};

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
        .ok_or_else(|| TjjError::InvalidSigningKey(format!("non-utf8 path: {}", path.display())))
}

pub fn current_jj_change_id() -> Result<String> {
    run_command("jj", &["log", "-r", "@", "--no-graph", "-T", "change_id"])
}

pub fn current_jj_commit_id_in(repo_root: &Path) -> Result<String> {
    run_command_in_dir("jj", &["log", "-r", "@", "--no-graph", "-T", "commit_id"], repo_root)
}

pub fn jj_diff_git_paths(repo_root: &Path, from: &str, to: &str, paths: &[String]) -> Result<String> {
    if paths.is_empty() {
        return Ok(String::new());
    }
    let mut args = vec!["diff", "--from", from, "--to", to, "--git"];
    args.extend(paths.iter().map(String::as_str));
    run_command_in_dir("jj", &args, repo_root)
}

pub fn jj_diff_name_only(repo_root: &Path, from: &str, to: &str) -> Result<Vec<String>> {
    let output = run_command_in_dir("jj", &["diff", "--from", from, "--to", to, "--name-only"], repo_root)?;
    Ok(output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect())
}

pub fn jj_restore_paths_from_revision(repo_root: &Path, from: &str, paths: &[String]) -> Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut args = vec!["restore", "--from", from];
    args.extend(paths.iter().map(String::as_str));
    run_command_in_dir("jj", &args, repo_root).map(|_| ())
}

pub fn git_apply_patch(repo_root: &Path, patch_path: &Path) -> Result<()> {
    let patch_arg = path_to_string(patch_path)?;
    run_command_in_dir("git", &["apply", "--allow-empty", &patch_arg], repo_root).map(|_| ())
}

pub fn current_git_commit() -> String {
    run_command("git", &["rev-parse", "--verify", "HEAD"]).unwrap_or_default()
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
