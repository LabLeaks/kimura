use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::error::{Result, TjjError};
use crate::model::{AcceptanceItem, AuditResult, TaskFile, TjjConfig};
use crate::vcs::{current_git_commit, current_jj_change_id};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditArtifact {
    pub version: u64,
    pub task_id: String,
    pub acceptance_id: String,
    pub auditor_profile: String,
    pub target: AuditArtifactTarget,
    pub reviewed_refs: Vec<String>,
    pub verdict: String,
    pub summary: String,
    pub created_at: String,
    pub signature: AuditArtifactSignature,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditArtifactTarget {
    pub jj_change_id: String,
    pub git_commit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditArtifactSignature {
    pub algorithm: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
struct SignableAuditArtifact<'a> {
    version: u64,
    task_id: &'a str,
    acceptance_id: &'a str,
    auditor_profile: &'a str,
    target: &'a AuditArtifactTarget,
    reviewed_refs: &'a [String],
    verdict: &'a str,
    summary: &'a str,
    created_at: &'a str,
}

fn artifact_path(
    repo_root: &Path,
    config: &TjjConfig,
    task_id: &str,
    acceptance_id: &str,
) -> PathBuf {
    repo_root
        .join(&config.artifact_directory)
        .join(task_id)
        .join(format!("{acceptance_id}.json"))
}

fn secret_path(repo_root: &Path, config: &TjjConfig) -> PathBuf {
    repo_root.join(&config.secret_path)
}

fn signable_payload(artifact: &AuditArtifact) -> Result<Vec<u8>> {
    serde_json::to_vec(&SignableAuditArtifact {
        version: artifact.version,
        task_id: &artifact.task_id,
        acceptance_id: &artifact.acceptance_id,
        auditor_profile: &artifact.auditor_profile,
        target: &artifact.target,
        reviewed_refs: &artifact.reviewed_refs,
        verdict: &artifact.verdict,
        summary: &artifact.summary,
        created_at: &artifact.created_at,
    })
    .map_err(|source| TjjError::JsonSerialize {
        context: "audit payload".to_string(),
        source,
    })
}

fn sign_artifact(secret: &[u8], artifact: &AuditArtifact) -> Result<String> {
    let payload = signable_payload(artifact)?;
    let mut mac = HmacSha256::new_from_slice(secret)
        .map_err(|err| TjjError::InvalidSigningKey(err.to_string()))?;
    mac.update(&payload);
    Ok(hex::encode(mac.finalize().into_bytes()))
}

pub fn read_audit_artifact(path: &Path) -> Result<AuditArtifact> {
    let raw = fs::read_to_string(path).map_err(|source| TjjError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    serde_json::from_str::<AuditArtifact>(&raw).map_err(|source| TjjError::JsonParse {
        path: path.to_path_buf(),
        source,
    })
}

pub fn verify_pass_artifact(
    repo_root: &Path,
    config: &TjjConfig,
    task: &TaskFile,
    acceptance_id: &str,
    auditor_profile: &str,
) -> Result<bool> {
    let path = artifact_path(repo_root, config, &task.id, acceptance_id);
    if !path.exists() {
        return Ok(false);
    }
    let artifact = read_audit_artifact(&path)?;
    let secret_path = secret_path(repo_root, config);
    let secret = fs::read(&secret_path).map_err(|source| TjjError::Io {
        context: format!("reading {}", secret_path.display()),
        source,
    })?;
    let expected_signature = sign_artifact(&secret, &artifact)?;
    let signatures_match = artifact.signature.algorithm == "hmac-sha256"
        && artifact.signature.value == expected_signature;
    let current_change_id = if task.jj.change_id.is_empty() {
        current_jj_change_id()?
    } else {
        task.jj.change_id.clone()
    };
    Ok(artifact.version == 1
        && !artifact.target.jj_change_id.is_empty()
        && !artifact.reviewed_refs.is_empty()
        && !artifact.summary.is_empty()
        && !artifact.created_at.is_empty()
        && artifact.task_id == task.id
        && artifact.acceptance_id == acceptance_id
        && artifact.auditor_profile == auditor_profile
        && artifact.target.jj_change_id == current_change_id
        && artifact.verdict == "pass"
        && signatures_match)
}

pub fn create_audit_artifact(
    repo_root: &Path,
    config: &TjjConfig,
    task: &TaskFile,
    acceptance: &AcceptanceItem,
    verdict: &str,
    summary: &str,
    auditor_profile_override: Option<&str>,
) -> Result<AuditResult> {
    let auditor_profile = auditor_profile_override
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .or_else(|| {
            if acceptance.auditor_profile.is_empty() {
                None
            } else {
                Some(acceptance.auditor_profile.clone())
            }
        })
        .unwrap_or_else(|| config.default_auditor_profile.clone());
    let target = AuditArtifactTarget {
        jj_change_id: if task.jj.change_id.is_empty() {
            current_jj_change_id()?
        } else {
            task.jj.change_id.clone()
        },
        git_commit: current_git_commit(),
    };
    let mut artifact = AuditArtifact {
        version: 1,
        task_id: task.id.clone(),
        acceptance_id: acceptance.id.clone(),
        auditor_profile: auditor_profile.clone(),
        target,
        reviewed_refs: task.context.refs.clone(),
        verdict: verdict.to_string(),
        summary: summary.to_string(),
        created_at: Utc::now().to_rfc3339(),
        signature: AuditArtifactSignature {
            algorithm: "hmac-sha256".to_string(),
            value: String::new(),
        },
    };
    let secret_path = secret_path(repo_root, config);
    let secret = fs::read(&secret_path).map_err(|source| TjjError::Io {
        context: format!("reading {}", secret_path.display()),
        source,
    })?;
    artifact.signature.value = sign_artifact(&secret, &artifact)?;

    let path = artifact_path(repo_root, config, &task.id, &acceptance.id);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| TjjError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    let rendered =
        serde_json::to_string_pretty(&artifact).map_err(|source| TjjError::JsonSerialize {
            context: format!("audit artifact {}", path.display()),
            source,
        })?;
    fs::write(&path, rendered).map_err(|source| TjjError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;

    Ok(AuditResult {
        task_id: task.id.clone(),
        acceptance_id: acceptance.id.clone(),
        verdict: verdict.to_string(),
        auditor_profile,
        artifact_path: path,
    })
}
