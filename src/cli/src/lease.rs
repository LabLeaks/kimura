use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::{Path, PathBuf};

use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::Serialize;
use sha2::Sha256;

use crate::error::{KimuraError, Result, TaskStateError};
pub use crate::lease_registry::{
    clear_active_task_workspace_lease, clear_active_task_workspace_lease_if_matches,
    load_active_task_workspace_lease,
};
pub(crate) use crate::lease_session::create_task_session_credential;
use crate::lease_session::{
    current_session_credential_path, revoke_task_session_credentials, session_master_secret,
    verify_session_credential,
};
use crate::model::{LeaseRuntimeState, LeaseStatusResult, LocalMode};
use crate::state::{read_or_create_secret, recovery_key_path};
use crate::wire::LeaseRuntimeStateDto;
use crate::workspace::{read_workspace_task_id, workspace_root_for, workspace_state_path};

type HmacSha256 = Hmac<Sha256>;
#[derive(Debug, Clone, Serialize)]
struct SignableLeaseRuntimeState<'a> {
    workspace: &'a str,
    workspace_root: &'a str,
    task_id: &'a str,
    session_id: &'a str,
    delegated_from_session_id: &'a str,
    mode: &'a str,
    description: &'a str,
    authorized_at: &'a str,
}

fn lease_runtime_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("runtime").join("leases")
}

pub fn lease_state_path(repo_root: &Path, workspace_name: &str) -> PathBuf {
    lease_runtime_dir(repo_root).join(format!("{workspace_name}.toml"))
}

fn ensure_lease_runtime_dir(repo_root: &Path) -> Result<()> {
    let path = lease_runtime_dir(repo_root);
    fs::create_dir_all(&path).map_err(|source| KimuraError::Io {
        context: format!("creating {}", path.display()),
        source,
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

fn recovery_key() -> Result<(PathBuf, Vec<u8>)> {
    let path = recovery_key_path()?;
    let key = read_or_create_secret(&path, "recovery key")?;
    Ok((path, key))
}

pub fn write_active_task_workspace_lease(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<()> {
    let session_id = crate::lease_registry::require_active_session_id(
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    )?;
    crate::lease_registry::write_active_task_workspace_lease(
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
        &session_id,
    )
}

fn sign_lease_state(secret: &[u8], state: &LeaseRuntimeState) -> Result<String> {
    let payload = serde_json::to_vec(&SignableLeaseRuntimeState {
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

pub fn ensure_recovery_key_from_stdin(command: &str) -> Result<()> {
    let (path, expected) = recovery_key()?;
    if io::stdin().is_terminal() {
        return Err(TaskStateError::ForceRequiresRecoveryKey {
            command: command.to_string(),
            path,
        }
        .into());
    }

    let mut provided = Vec::new();
    io::stdin()
        .read_to_end(&mut provided)
        .map_err(|source| KimuraError::Io {
            context: "reading recovery key from stdin".to_string(),
            source,
        })?;
    if provided.is_empty() {
        return Err(TaskStateError::ForceRequiresRecoveryKey {
            command: command.to_string(),
            path,
        }
        .into());
    }
    if provided != expected {
        return Err(TaskStateError::InvalidRecoveryKey {
            command: command.to_string(),
            path,
        }
        .into());
    }
    Ok(())
}

pub fn load_lease_state(path: &Path) -> Result<Option<LeaseRuntimeState>> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let state =
        toml::from_str::<LeaseRuntimeStateDto>(&raw).map_err(|source| KimuraError::TomlParse {
            path: path.to_path_buf(),
            source,
        })?;
    Ok(Some(state.into()))
}

pub fn write_lease_state(path: &Path, state: &LeaseRuntimeState) -> Result<()> {
    let dto = LeaseRuntimeStateDto::from(state);
    let rendered = toml::to_string(&dto).map_err(|source| KimuraError::TomlSerialize {
        context: format!("lease state {}", path.display()),
        source,
    })?;
    fs::write(path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

pub fn clear_lease_state(path: &Path) -> Result<()> {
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
) -> Result<LeaseStatusResult> {
    ensure_lease_runtime_dir(repo_root)?;
    clear_lease_state(&lease_state_path(repo_root, workspace_name))?;
    inspect_lease(repo_root, workspace_name)
}

fn lease_signature_valid(state: &LeaseRuntimeState) -> Result<bool> {
    if state.signature.trim().is_empty() {
        return Ok(false);
    }
    let secret = session_master_secret()?;
    Ok(sign_lease_state(&secret, state)? == state.signature)
}

pub fn writes_are_authorized(
    repo_root: &Path,
    workspace_name: &str,
    lease: Option<&LeaseRuntimeState>,
    active_task_id: &str,
) -> bool {
    let Some(state) = lease else {
        return false;
    };
    let Ok(expected_workspace_root) = workspace_root_for(repo_root, workspace_name) else {
        return false;
    };
    let expected_workspace_root = normalized_path_string(&expected_workspace_root);
    match lease_signature_valid(state) {
        Ok(true) => {
            !active_task_id.is_empty()
                && state.task_id == active_task_id
                && state.workspace == workspace_name
                && state.workspace_root == expected_workspace_root
        }
        _ => false,
    }
}

pub fn inspect_lease(repo_root: &Path, workspace_name: &str) -> Result<LeaseStatusResult> {
    ensure_lease_runtime_dir(repo_root)?;
    let lease_path = lease_state_path(repo_root, workspace_name);
    let lease = load_lease_state(&lease_path)?;
    let active_task_id = read_workspace_task_id(&workspace_state_path(repo_root, workspace_name));
    let signature_valid = match lease.as_ref() {
        Some(state) => lease_signature_valid(state)?,
        None => false,
    };
    let writes_authorized =
        writes_are_authorized(repo_root, workspace_name, lease.as_ref(), &active_task_id);

    Ok(LeaseStatusResult {
        workspace: workspace_name.to_string(),
        lease_path,
        active_task_id,
        writes_authorized,
        signature_valid,
        lease,
    })
}

pub fn acquire_task_lease(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    description: &str,
    mode: LocalMode,
) -> Result<LeaseStatusResult> {
    ensure_lease_runtime_dir(repo_root)?;
    let credential_path =
        current_session_credential_path(repo_root, workspace_name, workspace_root, task_id)?;
    let credential = verify_session_credential(
        &credential_path,
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    )?;
    let lease_path = lease_state_path(repo_root, workspace_name);
    let mut state = LeaseRuntimeState {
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
    state.signature = sign_lease_state(&secret, &state)?;
    write_lease_state(&lease_path, &state)?;
    inspect_lease(repo_root, workspace_name)
}

pub fn release_lease(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<LeaseStatusResult> {
    ensure_lease_runtime_dir(repo_root)?;
    let credential_path =
        current_session_credential_path(repo_root, workspace_name, workspace_root, task_id)?;
    let _credential = verify_session_credential(
        &credential_path,
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    )?;
    clear_lease_state(&lease_state_path(repo_root, workspace_name))?;
    revoke_task_session_credentials(repo_root, workspace_name, workspace_root, task_id)?;
    inspect_lease(repo_root, workspace_name)
}

pub fn force_revoke_task_workspace_authority(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<()> {
    clear_lease_state(&lease_state_path(repo_root, workspace_name))?;
    revoke_task_session_credentials(repo_root, workspace_name, workspace_root, task_id)?;
    clear_active_task_workspace_lease_if_matches(
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
    )?;
    Ok(())
}
