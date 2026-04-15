/**
@module KIMURA.RUNTIME.LOCAL_EXECUTION.AUTHORIZATION
Mints, stores, and verifies repo-local execution authorization for active local execution.
*/
// @fileimplements KIMURA.RUNTIME.LOCAL_EXECUTION.AUTHORIZATION
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::Serialize;
use sha2::Sha256;

use crate::error::{KimuraError, Result};
pub(crate) use crate::lease_session::create_task_session_credential;
use crate::lease_session::{
    current_session_credential_path, revoke_task_session_credentials, session_master_secret,
    verify_session_credential,
};
use crate::model::{ExecutionAuthorizationState, ExecutionAuthorizationStatusResult, LocalMode};
use crate::vcs::workspace_root_for;
use crate::wire::ExecutionAuthorizationStateDto;
use crate::workspace::{read_workspace_task_id, workspace_state_path};

type HmacSha256 = Hmac<Sha256>;
#[derive(Debug, Clone, Serialize)]
struct SignableExecutionAuthorizationState<'a> {
    workspace: &'a str,
    workspace_root: &'a str,
    task_id: &'a str,
    session_id: &'a str,
    delegated_from_session_id: &'a str,
    mode: &'a str,
    description: &'a str,
    authorized_at: &'a str,
}

fn execution_authorization_dir(repo_root: &Path) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("runtime")
        .join("execution-auth")
}

pub fn execution_authorization_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    execution_authorization_dir(repo_root).join(format!("{workspace_name}.toml"))
}

fn ensure_execution_authorization_dir(repo_root: &Path) -> Result<()> {
    let path = execution_authorization_dir(repo_root);
    for _ in 0..20 {
        match fs::create_dir_all(&path) {
            Ok(()) => return Ok(()),
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
                std::thread::sleep(std::time::Duration::from_millis(10));
                continue;
            }
            Err(source) => {
                return Err(KimuraError::Io {
                    context: format!("creating {}", path.display()),
                    source,
                });
            }
        }
    }
    Err(KimuraError::Io {
        context: format!("creating {}", path.display()),
        source: std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "execution authorization directory disappeared during create",
        ),
    })
}

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

pub fn normalized_path_string(path: &Path) -> String {
    fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

fn sign_execution_authorization_state(
    secret: &[u8],
    state: &ExecutionAuthorizationState,
) -> Result<String> {
    let payload = serde_json::to_vec(&SignableExecutionAuthorizationState {
        workspace: &state.workspace,
        workspace_root: &state.workspace_root,
        task_id: &state.task_id,
        session_id: &state.session_id,
        delegated_from_session_id: &state.delegated_from_session_id,
        mode: match state.mode {
            LocalMode::Do => "do",
            LocalMode::Try => "try",
        },
        description: &state.description,
        authorized_at: &state.authorized_at,
    })
    .map_err(|source| KimuraError::JsonSerialize {
        context: "task-workspace authorization payload".to_string(),
        source,
    })?;
    let mut mac = HmacSha256::new_from_slice(secret)
        .map_err(|err| KimuraError::InvalidSigningKey(err.to_string()))?;
    mac.update(&payload);
    Ok(hex::encode(mac.finalize().into_bytes()))
}

pub fn load_execution_authorization(path: &Path) -> Result<Option<ExecutionAuthorizationState>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(KimuraError::Io {
                context: format!("reading {}", path.display()),
                source,
            });
        }
    };
    let state = toml::from_str::<ExecutionAuthorizationStateDto>(&raw).map_err(|source| {
        KimuraError::TomlParse {
            path: path.to_path_buf(),
            source,
        }
    })?;
    Ok(Some(state.into()))
}

pub fn write_execution_authorization(
    path: &Path,
    state: &ExecutionAuthorizationState,
) -> Result<()> {
    let dto = ExecutionAuthorizationStateDto::from(state);
    let rendered = toml::to_string(&dto).map_err(|source| KimuraError::TomlSerialize {
        context: format!("execution authorization state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

pub fn clear_execution_authorization_file(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub fn clear_execution_authorization(
    repo_root: &Path,
    workspace_name: &str,
) -> Result<ExecutionAuthorizationStatusResult> {
    ensure_execution_authorization_dir(repo_root)?;
    clear_execution_authorization_file(&execution_authorization_path(repo_root, workspace_name))?;
    inspect_execution_authorization(repo_root, workspace_name)
}

pub(crate) fn execution_authorization_signature_valid(
    state: &ExecutionAuthorizationState,
) -> Result<bool> {
    if state.signature.trim().is_empty() {
        return Ok(false);
    }
    let secret = session_master_secret()?;
    Ok(sign_execution_authorization_state(&secret, state)? == state.signature)
}

pub fn writes_are_authorized(
    repo_root: &Path,
    workspace_name: &str,
    authorization: Option<&ExecutionAuthorizationState>,
    active_task_id: &str,
) -> bool {
    let Some(state) = authorization else {
        return false;
    };
    let Ok(expected_workspace_root) = workspace_root_for(repo_root, workspace_name) else {
        return false;
    };
    let expected_workspace_root = normalized_path_string(&expected_workspace_root);
    match execution_authorization_signature_valid(state) {
        Ok(true) => {
            !active_task_id.is_empty()
                && state.task_id == active_task_id
                && state.workspace == workspace_name
                && state.workspace_root == expected_workspace_root
        }
        _ => false,
    }
}

pub fn inspect_execution_authorization_for_active_task(
    repo_root: &Path,
    workspace_name: &str,
    active_task_id: &str,
) -> Result<ExecutionAuthorizationStatusResult> {
    ensure_execution_authorization_dir(repo_root)?;
    let authorization_path = execution_authorization_path(repo_root, workspace_name);
    let authorization = load_execution_authorization(&authorization_path)?;
    let signature_valid = match authorization.as_ref() {
        Some(state) => execution_authorization_signature_valid(state)?,
        None => false,
    };
    let writes_authorized = writes_are_authorized(
        repo_root,
        workspace_name,
        authorization.as_ref(),
        active_task_id,
    );

    Ok(ExecutionAuthorizationStatusResult {
        workspace: workspace_name.to_string(),
        authorization_path,
        active_task_id: active_task_id.to_string(),
        writes_authorized,
        signature_valid,
        authorization,
    })
}

pub fn inspect_execution_authorization(
    repo_root: &Path,
    workspace_name: &str,
) -> Result<ExecutionAuthorizationStatusResult> {
    let active_task_id = read_workspace_task_id(&workspace_state_path(repo_root, workspace_name))?;
    inspect_execution_authorization_for_active_task(repo_root, workspace_name, &active_task_id)
}

pub fn acquire_execution_authorization(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    description: &str,
    mode: LocalMode,
) -> Result<ExecutionAuthorizationStatusResult> {
    ensure_execution_authorization_dir(repo_root)?;
    let credential_path =
        current_session_credential_path(repo_root, workspace_name, workspace_root, task_id)?;
    let credential = verify_session_credential(
        &credential_path,
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    )?;
    let authorization_path = execution_authorization_path(repo_root, workspace_name);
    let mut state = ExecutionAuthorizationState {
        workspace: workspace_name.to_string(),
        workspace_root: normalized_path_string(workspace_root),
        task_id: task_id.to_string(),
        session_id: credential.session_id,
        delegated_from_session_id: credential.delegated_from_session_id,
        mode,
        description: description.trim().to_string(),
        authorized_at: now_rfc3339(),
        signature: String::new(),
    };
    let secret = session_master_secret()?;
    state.signature = sign_execution_authorization_state(&secret, &state)?;
    write_execution_authorization(&authorization_path, &state)?;
    inspect_execution_authorization(repo_root, workspace_name)
}

pub fn release_execution_authorization(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<ExecutionAuthorizationStatusResult> {
    ensure_execution_authorization_dir(repo_root)?;
    let credential_path =
        current_session_credential_path(repo_root, workspace_name, workspace_root, task_id)?;
    let _credential = verify_session_credential(
        &credential_path,
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    )?;
    clear_execution_authorization_file(&execution_authorization_path(repo_root, workspace_name))?;
    revoke_task_session_credentials(repo_root, workspace_name, workspace_root, task_id)?;
    inspect_execution_authorization(repo_root, workspace_name)
}
