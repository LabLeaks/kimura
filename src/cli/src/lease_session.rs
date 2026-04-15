/**
@module KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.SESSION_CREDENTIALS
Mints, reads, and revokes task-workspace session credentials in user-local XDG state.
*/
// @fileimplements KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.SESSION_CREDENTIALS
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{KimuraError, Result, TaskStateError};
use crate::state::{
    ensure_parent_dir, kimura_state_root, random_secret_bytes, read_or_create_secret,
};

type HmacSha256 = Hmac<Sha256>;

const SESSION_CREDENTIAL_ENV: &str = "KIMURA_SESSION_CREDENTIAL_PATH";

#[derive(Debug, Clone)]
pub(crate) struct VerifiedSessionCredential {
    pub session_id: String,
    pub delegated_from_session_id: String,
}

#[derive(Debug, Clone)]
pub(crate) struct CurrentSessionBinding {
    pub workspace: String,
    pub workspace_root: PathBuf,
    pub task_id: String,
}

#[derive(Debug, Clone)]
struct SessionCredential {
    version: u64,
    repo_root: String,
    workspace: String,
    workspace_root: String,
    task_id: String,
    session_id: String,
    delegated_from_session_id: String,
    issued_at: String,
    signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SessionCredentialDto {
    version: u64,
    repo_root: String,
    workspace: String,
    workspace_root: String,
    task_id: String,
    session_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    delegated_from_session_id: String,
    issued_at: String,
    signature: String,
}

#[derive(Debug, Clone, Serialize)]
struct SignableSessionCredential<'a> {
    version: u64,
    repo_root: &'a str,
    workspace: &'a str,
    workspace_root: &'a str,
    task_id: &'a str,
    session_id: &'a str,
    delegated_from_session_id: &'a str,
    issued_at: &'a str,
}

impl From<&SessionCredential> for SessionCredentialDto {
    fn from(value: &SessionCredential) -> Self {
        Self {
            version: value.version,
            repo_root: value.repo_root.clone(),
            workspace: value.workspace.clone(),
            workspace_root: value.workspace_root.clone(),
            task_id: value.task_id.clone(),
            session_id: value.session_id.clone(),
            delegated_from_session_id: value.delegated_from_session_id.clone(),
            issued_at: value.issued_at.clone(),
            signature: value.signature.clone(),
        }
    }
}

impl From<SessionCredentialDto> for SessionCredential {
    fn from(value: SessionCredentialDto) -> Self {
        Self {
            version: value.version,
            repo_root: value.repo_root,
            workspace: value.workspace,
            workspace_root: value.workspace_root,
            task_id: value.task_id,
            session_id: value.session_id,
            delegated_from_session_id: value.delegated_from_session_id,
            issued_at: value.issued_at,
            signature: value.signature,
        }
    }
}

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

fn normalized_path_string(path: &Path) -> String {
    fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

fn session_master_secret_path() -> Result<PathBuf> {
    Ok(kimura_state_root()?.join("task-workspace-master-key"))
}

pub(crate) fn session_master_secret() -> Result<Vec<u8>> {
    let path = session_master_secret_path()?;
    read_or_create_secret(&path, "task-workspace session master secret")
}

fn session_credentials_dir() -> Result<PathBuf> {
    Ok(kimura_state_root()?.join("task-workspace-sessions"))
}

fn session_credential_path_for_id(session_id: &str) -> Result<PathBuf> {
    Ok(session_credentials_dir()?.join(format!("{session_id}.json")))
}

fn active_session_dir() -> Result<PathBuf> {
    Ok(kimura_state_root()?.join("task-workspace-current"))
}

fn active_session_key(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> String {
    let payload = format!(
        "{}\n{}\n{}\n{}\n",
        normalized_path_string(repo_root),
        workspace_name,
        normalized_path_string(workspace_root),
        task_id
    );
    hex::encode(Sha256::digest(payload.as_bytes()))
}

fn active_session_path(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<PathBuf> {
    Ok(active_session_dir()?.join(format!(
        "{}.txt",
        active_session_key(repo_root, workspace_name, workspace_root, task_id)
    )))
}

pub(crate) fn read_active_session_id(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<Option<String>> {
    let path = active_session_path(repo_root, workspace_name, workspace_root, task_id)?;
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let session_id = raw.trim().to_string();
    if session_id.is_empty() {
        return Ok(None);
    }
    Ok(Some(session_id))
}

fn write_active_session_id(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    session_id: &str,
) -> Result<()> {
    let path = active_session_path(repo_root, workspace_name, workspace_root, task_id)?;
    ensure_parent_dir(&path)?;
    fs::write(&path, format!("{session_id}\n")).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

pub(crate) fn clear_active_session_id(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<()> {
    let path = active_session_path(repo_root, workspace_name, workspace_root, task_id)?;
    if path.exists() {
        fs::remove_file(&path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

fn remove_matching_session_credentials(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<()> {
    let sessions_dir = session_credentials_dir()?;
    if !sessions_dir.exists() {
        return Ok(());
    }

    for entry in fs::read_dir(&sessions_dir).map_err(|source| KimuraError::Io {
        context: format!("reading {}", sessions_dir.display()),
        source,
    })? {
        let entry = entry.map_err(|source| KimuraError::Io {
            context: format!("reading {}", sessions_dir.display()),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        let Ok(credential) = read_session_credential(&path) else {
            continue;
        };
        if credential.repo_root == normalized_path_string(repo_root)
            && credential.workspace == workspace_name
            && credential.workspace_root == normalized_path_string(workspace_root)
            && credential.task_id == task_id
        {
            fs::remove_file(&path).map_err(|source| KimuraError::Io {
                context: format!("removing {}", path.display()),
                source,
            })?;
        }
    }

    Ok(())
}

fn sign_session_credential(secret: &[u8], credential: &SessionCredential) -> Result<String> {
    let payload = serde_json::to_vec(&SignableSessionCredential {
        version: credential.version,
        repo_root: &credential.repo_root,
        workspace: &credential.workspace,
        workspace_root: &credential.workspace_root,
        task_id: &credential.task_id,
        session_id: &credential.session_id,
        delegated_from_session_id: &credential.delegated_from_session_id,
        issued_at: &credential.issued_at,
    })
    .map_err(|source| KimuraError::JsonSerialize {
        context: "task-workspace session credential payload".to_string(),
        source,
    })?;
    let mut mac = HmacSha256::new_from_slice(secret)
        .map_err(|err| KimuraError::InvalidSigningKey(err.to_string()))?;
    mac.update(&payload);
    Ok(hex::encode(mac.finalize().into_bytes()))
}

fn read_session_credential(path: &Path) -> Result<SessionCredential> {
    let raw = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let dto = serde_json::from_str::<SessionCredentialDto>(&raw).map_err(|source| {
        KimuraError::JsonParse {
            path: path.to_path_buf(),
            source,
        }
    })?;
    Ok(dto.into())
}

pub(crate) fn current_session_binding_from_env(repo_root: &Path) -> Option<CurrentSessionBinding> {
    let path = std::env::var_os(SESSION_CREDENTIAL_ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)?;
    let credential = read_session_credential(&path).ok()?;
    let secret = session_master_secret().ok()?;
    let expected_signature = sign_session_credential(&secret, &credential).ok()?;
    if credential.version != 1
        || credential.signature != expected_signature
        || credential.repo_root != normalized_path_string(repo_root)
    {
        return None;
    }
    let workspace_root = PathBuf::from(&credential.workspace_root);
    let current_session_id = read_active_session_id(
        repo_root,
        &credential.workspace,
        &workspace_root,
        &credential.task_id,
    )
    .ok()??;
    if current_session_id != credential.session_id {
        return None;
    }
    Some(CurrentSessionBinding {
        workspace: credential.workspace,
        workspace_root,
        task_id: credential.task_id,
    })
}

pub(crate) fn current_session_credential_path(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<PathBuf> {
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

pub(crate) fn verify_session_credential(
    path: &Path,
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<VerifiedSessionCredential> {
    let credential = read_session_credential(path)?;
    let secret = session_master_secret()?;
    let expected_signature = sign_session_credential(&secret, &credential)?;
    let repo_root_string = normalized_path_string(repo_root);
    let workspace_root_string = normalized_path_string(workspace_root);
    let current_session_id =
        read_active_session_id(repo_root, workspace_name, workspace_root, task_id)?;
    if credential.version != 1
        || credential.signature != expected_signature
        || credential.repo_root != repo_root_string
        || credential.workspace != workspace_name
        || credential.workspace_root != workspace_root_string
        || credential.task_id != task_id
        || current_session_id.as_deref() != Some(credential.session_id.as_str())
    {
        return Err(TaskStateError::SessionCredentialMismatch {
            workspace: workspace_name.to_string(),
        }
        .into());
    }
    Ok(VerifiedSessionCredential {
        session_id: credential.session_id,
        delegated_from_session_id: credential.delegated_from_session_id,
    })
}

pub(crate) fn create_task_session_credential(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<PathBuf> {
    let secret = session_master_secret()?;
    remove_matching_session_credentials(repo_root, workspace_name, workspace_root, task_id)?;
    let session_id = hex::encode(random_secret_bytes(16)?);
    let mut credential = SessionCredential {
        version: 1,
        repo_root: normalized_path_string(repo_root),
        workspace: workspace_name.to_string(),
        workspace_root: normalized_path_string(workspace_root),
        task_id: task_id.to_string(),
        session_id: session_id.clone(),
        delegated_from_session_id: String::new(),
        issued_at: now_rfc3339(),
        signature: String::new(),
    };
    credential.signature = sign_session_credential(&secret, &credential)?;
    let path = session_credential_path_for_id(&session_id)?;
    ensure_parent_dir(&path)?;
    let rendered = serde_json::to_string_pretty(&SessionCredentialDto::from(&credential)).map_err(
        |source| KimuraError::JsonSerialize {
            context: format!("task-workspace session credential {}", path.display()),
            source,
        },
    )?;
    fs::write(&path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    write_active_session_id(
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
        &session_id,
    )?;
    Ok(path)
}

pub(crate) fn revoke_task_session_credentials(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<()> {
    clear_active_session_id(repo_root, workspace_name, workspace_root, task_id)?;
    remove_matching_session_credentials(repo_root, workspace_name, workspace_root, task_id)
}
