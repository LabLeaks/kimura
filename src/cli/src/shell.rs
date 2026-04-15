/**
@module KIMURA.EDGE.SHELL_INTEGRATION
Owns shell handoff script rendering, environment projection, and shell bootstrap helpers for interactive task entry.
*/
// @fileimplements KIMURA.EDGE.SHELL_INTEGRATION
use std::env;
use std::path::{Path, PathBuf};

pub fn program_shell() -> String {
    env::var("SHELL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "/bin/sh".to_string())
}

pub fn normalize_supported_shell_name(shell: &str) -> Option<&'static str> {
    let trimmed = shell.trim();
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.rsplit('/').next().unwrap_or(trimmed) {
        "bash" => Some("bash"),
        "zsh" => Some("zsh"),
        _ => None,
    }
}

pub fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

pub fn render_task_shell_enter(
    workspace_root: &Path,
    workspace_name: &str,
    session_credential_path: &Path,
) -> String {
    [
        format!("cd {}", shell_quote(&workspace_root.display().to_string())),
        format!(
            "export KIMURA_WORKSPACE_NAME={}",
            shell_quote(workspace_name)
        ),
        format!(
            "export KIMURA_SESSION_CREDENTIAL_PATH={}",
            shell_quote(&session_credential_path.display().to_string())
        ),
    ]
    .join("\n")
}

pub fn render_task_shell_exit(
    repo_root: &Path,
    leave_workspace: bool,
    clear_session_env: bool,
) -> String {
    let mut lines = Vec::new();
    if leave_workspace {
        lines.push(format!(
            "cd {}",
            shell_quote(&repo_root.display().to_string())
        ));
    }
    if clear_session_env {
        lines.push("unset KIMURA_WORKSPACE_NAME".to_string());
        lines.push("unset KIMURA_SESSION_CREDENTIAL_PATH".to_string());
    }
    if lines.is_empty() {
        ":".to_string()
    } else {
        lines.join("\n")
    }
}

pub fn shell_handoff_enabled() -> bool {
    env::var("KIMURA_SHELL_HANDOFF")
        .ok()
        .map(|value| matches!(value.as_str(), "1" | "true" | "yes"))
        .unwrap_or(false)
}

pub fn current_executable_path() -> PathBuf {
    env::current_exe().unwrap_or_else(|_| PathBuf::from("kimura"))
}

pub fn render_shell_init(shell: &str, executable_path: &Path) -> String {
    let executable = shell_quote(&executable_path.display().to_string());
    let function_body = format!(
        r#"
kimura() {{
  case "$1:$2" in
    task:start|task:resume|task:pause|task:cancel|rollup:*)
      local __kimura_handoff
      __kimura_handoff="$(KIMURA_SHELL_HANDOFF=1 {executable} "$@")"
      local __kimura_status=$?
      if [ $__kimura_status -eq 0 ]; then
        eval "$__kimura_handoff"
      fi
      return $__kimura_status
      ;;
    *)
      {executable} "$@"
      ;;
  esac
}}
"#
    );

    match normalize_supported_shell_name(shell) {
        Some(_) => function_body.trim().to_string(),
        None => format!("# unsupported shell: {shell}"),
    }
}
