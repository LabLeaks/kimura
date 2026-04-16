/**
@module KIMURA.RUNTIME.LOCAL_EXECUTION.AUTHORIZATION
Mints, stores, and verifies user-local execution authorization for active local execution.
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
use crate::lease_session::revoke_task_session_credentials;
use crate::model::{ExecutionAuthorizationState, ExecutionAuthorizationStatusResult, LocalMode};
use crate::session_binding::verify_current_session;
pub use crate::state::normalized_path_string;
use crate::state::{read_or_create_secret, repo_scoped_state_dir_under};
use crate::wire::ExecutionAuthorizationStateDto;
use crate::workflow_authority::signed_privileged_workflow_authority_matches;
use crate::workspace::{read_workspace_task_id, workspace_state_path};
use crate::workspace_discovery::workspace_root_for;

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

pub(crate) fn execution_authorization_dir_under(state_root: &Path, repo_root: &Path) -> PathBuf {
    repo_scoped_state_dir_under(state_root, repo_root, "execution-auth")
}

pub(crate) fn execution_authorization_secret_path_under(state_root: &Path) -> PathBuf {
    state_root.join("execution-authorization-signing-key")
}

pub(crate) fn execution_authorization_secret() -> Result<Vec<u8>> {
    let path = execution_authorization_secret_path_under(&crate::state::kimura_state_root()?);
    read_or_create_secret(&path, "execution authorization signing secret")
}

pub(crate) fn execution_authorization_path_under(
    state_root: &Path,
    repo_root: &Path,
    workspace_name: &str,
) -> PathBuf {
    execution_authorization_dir_under(state_root, repo_root).join(format!("{workspace_name}.toml"))
}

pub fn execution_authorization_path(repo_root: &Path, workspace_name: &str) -> Result<PathBuf> {
    Ok(execution_authorization_path_under(
        &crate::state::kimura_state_root()?,
        repo_root,
        workspace_name,
    ))
}

pub(crate) fn ensure_execution_authorization_dir(repo_root: &Path) -> Result<()> {
    let path = execution_authorization_dir_under(&crate::state::kimura_state_root()?, repo_root);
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
    if raw.trim().is_empty() {
        return Ok(None);
    }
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
    clear_execution_authorization_file(&execution_authorization_path(repo_root, workspace_name)?)?;
    inspect_execution_authorization(repo_root, workspace_name)
}

pub(crate) fn execution_authorization_signature_valid(
    state: &ExecutionAuthorizationState,
) -> Result<bool> {
    if state.signature.trim().is_empty() {
        return Ok(false);
    }
    let secret = execution_authorization_secret()?;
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
    let authorization_path = execution_authorization_path(repo_root, workspace_name)?;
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
    let credential = verify_current_session(repo_root, workspace_name, workspace_root, task_id)?;
    let authorization_path = execution_authorization_path(repo_root, workspace_name)?;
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
    let secret = execution_authorization_secret()?;
    state.signature = sign_execution_authorization_state(&secret, &state)?;
    write_execution_authorization(&authorization_path, &state)?;
    inspect_execution_authorization(repo_root, workspace_name)
}

pub fn grant_system_execution_authorization(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    description: &str,
    mode: LocalMode,
) -> Result<ExecutionAuthorizationStatusResult> {
    ensure_execution_authorization_dir(repo_root)?;
    let existing =
        inspect_execution_authorization_for_active_task(repo_root, workspace_name, task_id)?;
    match existing.authorization.as_ref() {
        Some(authorization)
            if authorization.task_id == task_id
                && existing.signature_valid
                && existing.writes_authorized =>
        {
            return Ok(existing);
        }
        Some(authorization) if authorization.task_id == task_id => {
            return Err(KimuraError::TaskState(
                crate::error::TaskStateError::InvalidLeaseSignature {
                    workspace: workspace_name.to_string(),
                },
            ));
        }
        Some(_) => {
            return Err(KimuraError::TaskState(
                crate::error::TaskStateError::ExecutionAuthorizationAlreadyActive {
                    workspace: workspace_name.to_string(),
                },
            ));
        }
        None => {}
    }

    let authorization_path = execution_authorization_path(repo_root, workspace_name)?;
    let mut state = ExecutionAuthorizationState {
        workspace: workspace_name.to_string(),
        workspace_root: normalized_path_string(workspace_root),
        task_id: task_id.to_string(),
        session_id: "system".to_string(),
        delegated_from_session_id: "system".to_string(),
        mode,
        description: description.trim().to_string(),
        authorized_at: now_rfc3339(),
        signature: String::new(),
    };
    let secret = execution_authorization_secret()?;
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
    ensure_execution_authorization_release_allowed(
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    )?;
    clear_execution_authorization_file(&execution_authorization_path(repo_root, workspace_name)?)?;
    revoke_task_session_credentials(repo_root, workspace_name, workspace_root, task_id)?;
    inspect_execution_authorization(repo_root, workspace_name)
}

pub fn ensure_execution_authorization_release_allowed(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<()> {
    if signed_privileged_workflow_authority_matches(
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    )? {
        return Ok(());
    }
    let _credential = verify_current_session(repo_root, workspace_name, workspace_root, task_id)?;
    Ok(())
}
