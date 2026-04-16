/**
@module KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.WORKFLOW_AUTHORITY
Signs and verifies privileged workflow authority grants for reviewer or orchestrator control over task-local closeout paths.
*/
// @fileimplements KIMURA.RUNTIME.WORKSPACE_LIFECYCLE.WORKFLOW_AUTHORITY
use std::path::Path;

use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::error::{KimuraError, Result};
use crate::lease_session::{session_master_secret, session_master_secret_path_under};
use crate::state::{normalized_path_string, read_or_create_secret};

type HmacSha256 = Hmac<Sha256>;

const SESSION_ID_ENV: &str = "KIMURA_SESSION_ID";
const WORKFLOW_AUTHORITY_ENV: &str = "KIMURA_WORKFLOW_AUTHORITY";
const WORKFLOW_AUTHORITY_SIGNATURE_ENV: &str = "KIMURA_WORKFLOW_AUTHORITY_SIGNATURE";
const PRIVILEGED_WORKFLOW_AUTHORITY: &str = "privileged";

fn optional_nonempty_utf8_env(key: &str) -> Result<Option<String>> {
    match std::env::var_os(key) {
        Some(value) if value.is_empty() => Err(KimuraError::ConfigShape(format!("empty {key}"))),
        Some(value) => value
            .into_string()
            .map(Some)
            .map_err(|_| KimuraError::ConfigShape(format!("{key} contains non-UTF-8 data"))),
        None => Ok(None),
    }
}

fn sign_workflow_authority_grant(
    secret: &[u8],
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    session_id: &str,
    authority: &str,
) -> Result<String> {
    let payload = format!(
        "{}\n{}\n{}\n{}\n{}\n{}\n",
        normalized_path_string(repo_root),
        workspace_name,
        normalized_path_string(workspace_root),
        task_id,
        session_id,
        authority
    );
    let mut mac = HmacSha256::new_from_slice(secret)
        .map_err(|err| KimuraError::InvalidSigningKey(err.to_string()))?;
    mac.update(payload.as_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

pub(crate) fn signed_privileged_workflow_authority_matches(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
) -> Result<bool> {
    let Some(authority) = optional_nonempty_utf8_env(WORKFLOW_AUTHORITY_ENV)? else {
        return Ok(false);
    };
    if authority != PRIVILEGED_WORKFLOW_AUTHORITY {
        return Ok(false);
    }
    let Some(signature) = optional_nonempty_utf8_env(WORKFLOW_AUTHORITY_SIGNATURE_ENV)?
        .filter(|value| !value.trim().is_empty())
    else {
        return Err(KimuraError::ConfigShape(format!(
            "missing {WORKFLOW_AUTHORITY_SIGNATURE_ENV} for privileged workflow authority"
        )));
    };
    let Some(session_id) =
        optional_nonempty_utf8_env(SESSION_ID_ENV)?.filter(|value| !value.trim().is_empty())
    else {
        return Err(KimuraError::ConfigShape(format!(
            "missing {SESSION_ID_ENV} for privileged workflow authority"
        )));
    };
    let secret = session_master_secret()?;
    let expected = sign_workflow_authority_grant(
        &secret,
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
        &session_id,
        &authority,
    )?;
    Ok(signature == expected)
}

pub(crate) fn privileged_workflow_authority_env_under(
    state_root: &Path,
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    session_id: &str,
) -> Result<Vec<(String, String)>> {
    let secret = read_or_create_secret(
        &session_master_secret_path_under(state_root),
        "task-workspace session master secret",
    )?;
    let authority = PRIVILEGED_WORKFLOW_AUTHORITY.to_string();
    let signature = sign_workflow_authority_grant(
        &secret,
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
        session_id,
        &authority,
    )?;
    Ok(vec![
        (WORKFLOW_AUTHORITY_ENV.to_string(), authority),
        (WORKFLOW_AUTHORITY_SIGNATURE_ENV.to_string(), signature),
    ])
}

pub(crate) fn privileged_workflow_authority_env(
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    session_id: &str,
) -> Result<Vec<(String, String)>> {
    privileged_workflow_authority_env_under(
        &crate::state::kimura_state_root()?,
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
        session_id,
    )
}
