/**
@module KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.SESSION_BINDING
Resolves the current task-workspace session binding from launched env, credential paths, or active session registry and fails closed on malformed bindings.
*/
// @fileimplements KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.SESSION_BINDING
use std::path::{Path, PathBuf};

use crate::active_session_registry::read_active_session_id;
use crate::error::{KimuraError, Result, TaskStateError};
use crate::lease_session::{
    binding_from_session_credential_path, session_credential_path_for_id,
    verify_session_credential, VerifiedSessionCredential,
};
use crate::state::normalized_path_string;

const SESSION_CREDENTIAL_ENV: &str = "KIMURA_SESSION_CREDENTIAL_PATH";
const SESSION_ID_ENV: &str = "KIMURA_SESSION_ID";

#[derive(Debug, Clone)]
pub(crate) struct CurrentSessionBinding {
    pub workspace: String,
    pub workspace_root: PathBuf,
    pub task_id: String,
}

fn invalid_session_binding(context: impl Into<String>) -> KimuraError {
    TaskStateError::InvalidSessionBinding {
        context: context.into(),
    }
    .into()
}

fn launched_binding_env_present() -> bool {
    [
        SESSION_ID_ENV,
        "KIMURA_WORKSPACE_NAME",
        "KIMURA_TASK_WORKSPACE_ROOT",
        "KIMURA_TASK_ID",
        "KIMURA_REPO_ROOT",
    ]
    .into_iter()
    .any(|key| std::env::var_os(key).is_some())
}

fn launched_session_id_from_env() -> Result<Option<String>> {
    match std::env::var_os(SESSION_ID_ENV) {
        Some(value) if value.is_empty() => Err(invalid_session_binding(
            "empty KIMURA_SESSION_ID for launched task-workspace session binding",
        )),
        Some(value) => value
            .into_string()
            .map(Some)
            .map_err(|_| invalid_session_binding("KIMURA_SESSION_ID contains non-UTF-8 data")),
        None => Ok(None),
    }
}

fn required_nonempty_utf8_env(key: &str, session_id: &str) -> Result<String> {
    match std::env::var_os(key) {
        Some(value) if value.is_empty() => Err(invalid_session_binding(format!(
            "empty {key} for launched session {session_id}"
        ))),
        Some(value) => value.into_string().map_err(|_| {
            invalid_session_binding(format!(
                "{key} contains non-UTF-8 data for launched session {session_id}"
            ))
        }),
        None => Err(invalid_session_binding(format!(
            "missing {key} for launched session {session_id}"
        ))),
    }
}

fn verify_bound_session_id(
    session_id: &str,
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<VerifiedSessionCredential> {
    let current_session_id =
        read_active_session_id(repo_root, workspace_name, workspace_root, task_id)?;
    if current_session_id.as_deref() != Some(session_id) {
        return Err(TaskStateError::SessionCredentialMismatch {
            workspace: workspace_name.to_string(),
        }
        .into());
    }
    Ok(VerifiedSessionCredential {
        session_id: session_id.to_string(),
        delegated_from_session_id: String::new(),
    })
}

pub(crate) fn current_session_binding_from_env(
    repo_root: &Path,
) -> Result<Option<CurrentSessionBinding>> {
    if let Some(session_id) = launched_session_id_from_env()? {
        let workspace = required_nonempty_utf8_env("KIMURA_WORKSPACE_NAME", &session_id)?;
        let workspace_root = std::env::var_os("KIMURA_TASK_WORKSPACE_ROOT")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .ok_or_else(|| {
                invalid_session_binding(format!(
                    "missing KIMURA_TASK_WORKSPACE_ROOT for launched session {session_id}"
                ))
            })?;
        let task_id = required_nonempty_utf8_env("KIMURA_TASK_ID", &session_id)?;
        let launched_repo_root = required_nonempty_utf8_env("KIMURA_REPO_ROOT", &session_id)?;
        if launched_repo_root != normalized_path_string(repo_root) {
            return Err(invalid_session_binding(format!(
                "launched repo root {launched_repo_root} does not match {}",
                normalized_path_string(repo_root)
            )));
        }
        verify_bound_session_id(
            &session_id,
            repo_root,
            &workspace,
            &workspace_root,
            &task_id,
        )?;
        return Ok(Some(CurrentSessionBinding {
            workspace,
            workspace_root,
            task_id,
        }));
    }

    if launched_binding_env_present() {
        return Err(invalid_session_binding(
            "missing KIMURA_SESSION_ID for launched task-workspace session binding",
        ));
    }

    let path = std::env::var_os(SESSION_CREDENTIAL_ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let Some(path) = path else {
        return Ok(None);
    };
    let binding = binding_from_session_credential_path(&path, repo_root)?;
    Ok(Some(CurrentSessionBinding {
        workspace: binding.workspace,
        workspace_root: binding.workspace_root,
        task_id: binding.task_id,
    }))
}

pub(crate) fn verify_current_session(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<VerifiedSessionCredential> {
    if let Some(session_id) = launched_session_id_from_env()? {
        return verify_bound_session_id(
            &session_id,
            repo_root,
            workspace_name,
            workspace_root,
            task_id,
        );
    }

    if launched_binding_env_present() {
        return Err(invalid_session_binding(
            "missing KIMURA_SESSION_ID for launched task-workspace session binding",
        ));
    }

    if let Some(value) = std::env::var_os(SESSION_CREDENTIAL_ENV).filter(|value| !value.is_empty())
    {
        return verify_session_credential(
            &PathBuf::from(value),
            repo_root,
            workspace_name,
            workspace_root,
            task_id,
        );
    }

    let Some(session_id) =
        read_active_session_id(repo_root, workspace_name, workspace_root, task_id)?
    else {
        return Err(TaskStateError::MissingSessionCredential {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    let path = session_credential_path_for_id(&session_id)?;
    verify_session_credential(&path, repo_root, workspace_name, workspace_root, task_id)
}

pub(crate) fn current_session_credential_path(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<PathBuf> {
    if launched_session_id_from_env()?.is_some() || launched_binding_env_present() {
        let credential =
            verify_current_session(repo_root, workspace_name, workspace_root, task_id)?;
        return session_credential_path_for_id(&credential.session_id);
    }

    if let Some(value) = std::env::var_os(SESSION_CREDENTIAL_ENV).filter(|value| !value.is_empty())
    {
        return Ok(PathBuf::from(value));
    }

    let Some(session_id) =
        read_active_session_id(repo_root, workspace_name, workspace_root, task_id)?
    else {
        return Err(TaskStateError::MissingSessionCredential {
            workspace: workspace_name.to_string(),
        }
        .into());
    };
    session_credential_path_for_id(&session_id)
}
