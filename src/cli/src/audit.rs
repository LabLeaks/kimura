use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{KimuraError, Result};
use crate::model::{
    AcceptanceItem, KimuraConfig, ReviewPacket, ReviewVerdict, SignoffResult, TaskFile,
};
use crate::vcs::{current_git_commit, current_jj_change_id};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone)]
pub struct ReviewArtifact {
    pub version: u64,
    pub task_id: String,
    pub review_id: String,
    pub reviewer_profile: String,
    pub contract_digest: String,
    pub target: ReviewArtifactTarget,
    pub reviewed_refs: Vec<String>,
    pub verdict: ReviewVerdict,
    pub summary: String,
    pub created_at: String,
    pub signature: ReviewArtifactSignature,
}

#[derive(Debug, Clone)]
pub struct ReviewArtifactTarget {
    pub jj_change_id: String,
    pub git_commit: String,
}

#[derive(Debug, Clone)]
pub struct ReviewArtifactSignature {
    pub algorithm: ReviewSignatureAlgorithm,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewSignatureAlgorithm {
    HmacSha256,
}

impl ReviewSignatureAlgorithm {
    fn from_wire(value: &str) -> Result<Self> {
        match value {
            "hmac-sha256" => Ok(Self::HmacSha256),
            other => Err(KimuraError::ConfigShape(format!(
                "unsupported review signature algorithm: {other}"
            ))),
        }
    }

    fn as_wire(self) -> &'static str {
        match self {
            Self::HmacSha256 => "hmac-sha256",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ReviewArtifactDto {
    version: u64,
    task_id: String,
    review_id: String,
    reviewer_profile: String,
    contract_digest: String,
    target: ReviewArtifactTargetDto,
    reviewed_refs: Vec<String>,
    verdict: ReviewVerdict,
    summary: String,
    created_at: String,
    signature: ReviewArtifactSignatureDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ReviewArtifactTargetDto {
    jj_change_id: String,
    git_commit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ReviewArtifactSignatureDto {
    algorithm: String,
    value: String,
}

impl From<&ReviewArtifact> for ReviewArtifactDto {
    fn from(value: &ReviewArtifact) -> Self {
        Self {
            version: value.version,
            task_id: value.task_id.clone(),
            review_id: value.review_id.clone(),
            reviewer_profile: value.reviewer_profile.clone(),
            contract_digest: value.contract_digest.clone(),
            target: (&value.target).into(),
            reviewed_refs: value.reviewed_refs.clone(),
            verdict: value.verdict,
            summary: value.summary.clone(),
            created_at: value.created_at.clone(),
            signature: (&value.signature).into(),
        }
    }
}

impl From<ReviewArtifactTargetDto> for ReviewArtifactTarget {
    fn from(value: ReviewArtifactTargetDto) -> Self {
        Self {
            jj_change_id: value.jj_change_id,
            git_commit: value.git_commit,
        }
    }
}

impl From<&ReviewArtifactTarget> for ReviewArtifactTargetDto {
    fn from(value: &ReviewArtifactTarget) -> Self {
        Self {
            jj_change_id: value.jj_change_id.clone(),
            git_commit: value.git_commit.clone(),
        }
    }
}

impl From<&ReviewArtifactSignature> for ReviewArtifactSignatureDto {
    fn from(value: &ReviewArtifactSignature) -> Self {
        Self {
            algorithm: value.algorithm.as_wire().to_string(),
            value: value.value.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct SignableReviewArtifact<'a> {
    version: u64,
    task_id: &'a str,
    review_id: &'a str,
    reviewer_profile: &'a str,
    contract_digest: &'a str,
    target: ReviewArtifactTargetDto,
    reviewed_refs: &'a [String],
    verdict: &'a str,
    summary: &'a str,
    created_at: &'a str,
}

#[derive(Debug, Clone, Serialize)]
struct ReviewContract<'a> {
    task_id: &'a str,
    title: &'a str,
    description: &'a str,
    planned_work: &'a [String],
    context_refs: &'a [String],
    context_guidance: &'a [String],
    review: ReviewContractItem<'a>,
}

#[derive(Debug, Clone, Serialize)]
struct ReviewContractItem<'a> {
    id: &'a str,
    item_type: &'a str,
    description: &'a str,
    reviewer_profile: &'a str,
}

fn artifact_path(
    repo_root: &Path,
    config: &KimuraConfig,
    task_id: &str,
    review_id: &str,
) -> PathBuf {
    repo_root
        .join(&config.artifact_directory)
        .join(task_id)
        .join(format!("{review_id}.json"))
}

fn review_artifact_from_dto(value: ReviewArtifactDto) -> Result<ReviewArtifact> {
    Ok(ReviewArtifact {
        version: value.version,
        task_id: value.task_id,
        review_id: value.review_id,
        reviewer_profile: value.reviewer_profile,
        contract_digest: value.contract_digest,
        target: value.target.into(),
        reviewed_refs: value.reviewed_refs,
        verdict: value.verdict,
        summary: value.summary,
        created_at: value.created_at,
        signature: ReviewArtifactSignature {
            algorithm: ReviewSignatureAlgorithm::from_wire(&value.signature.algorithm)?,
            value: value.signature.value,
        },
    })
}

fn fail_artifact_path(
    repo_root: &Path,
    config: &KimuraConfig,
    task_id: &str,
    review_id: &str,
    created_at: &str,
) -> PathBuf {
    repo_root
        .join(&config.artifact_directory)
        .join(task_id)
        .join("failures")
        .join(review_id)
        .join(format!("{created_at}.json"))
}

fn kimura_state_root() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("XDG_STATE_HOME") {
        let path = PathBuf::from(path);
        if !path.as_os_str().is_empty() {
            return Ok(path.join("kimura"));
        }
    }

    let home = std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| {
            KimuraError::ConfigShape("unable to resolve HOME or XDG_STATE_HOME".to_string())
        })?;
    Ok(home.join(".local").join("state").join("kimura"))
}

fn signing_secret_path() -> Result<PathBuf> {
    Ok(kimura_state_root()?.join("signoff-secret"))
}

fn created_at_slug(created_at: &str) -> String {
    created_at
        .chars()
        .map(|ch| match ch {
            '0'..='9' | 'A'..='Z' | 'a'..='z' => ch,
            _ => '-',
        })
        .collect()
}

fn find_review<'a>(task: &'a TaskFile, review_id: &str) -> Option<&'a AcceptanceItem> {
    task.acceptance.iter().find(|item| item.id == review_id)
}

fn review_contract_digest(task: &TaskFile, review: &AcceptanceItem) -> Result<String> {
    let payload = serde_json::to_vec(&ReviewContract {
        task_id: &task.id,
        title: &task.title,
        description: &task.description,
        planned_work: &task.planned_work,
        context_refs: &task.context.refs,
        context_guidance: &task.context.guidance,
        review: ReviewContractItem {
            id: &review.id,
            item_type: review.item_type.as_str(),
            description: &review.description,
            reviewer_profile: &review.reviewer_profile,
        },
    })
    .map_err(|source| KimuraError::JsonSerialize {
        context: "review contract payload".to_string(),
        source,
    })?;
    Ok(hex::encode(Sha256::digest(payload)))
}

fn signable_payload(artifact: &ReviewArtifact) -> Result<Vec<u8>> {
    serde_json::to_vec(&SignableReviewArtifact {
        version: artifact.version,
        task_id: &artifact.task_id,
        review_id: &artifact.review_id,
        reviewer_profile: &artifact.reviewer_profile,
        contract_digest: &artifact.contract_digest,
        target: (&artifact.target).into(),
        reviewed_refs: &artifact.reviewed_refs,
        verdict: artifact.verdict.as_str(),
        summary: &artifact.summary,
        created_at: &artifact.created_at,
    })
    .map_err(|source| KimuraError::JsonSerialize {
        context: "review payload".to_string(),
        source,
    })
}

fn sign_artifact(secret: &[u8], artifact: &ReviewArtifact) -> Result<String> {
    let payload = signable_payload(artifact)?;
    let mut mac = HmacSha256::new_from_slice(secret)
        .map_err(|err| KimuraError::InvalidSigningKey(err.to_string()))?;
    mac.update(&payload);
    Ok(hex::encode(mac.finalize().into_bytes()))
}

fn artifact_target(task: &TaskFile) -> Result<ReviewArtifactTarget> {
    Ok(ReviewArtifactTarget {
        jj_change_id: if task.jj.change_id.is_empty() {
            current_jj_change_id()?
        } else {
            task.jj.change_id.clone()
        },
        git_commit: current_git_commit(),
    })
}

pub fn read_review_artifact(path: &Path) -> Result<ReviewArtifact> {
    let raw = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let dto = serde_json::from_str::<ReviewArtifactDto>(&raw).map_err(|source| {
        KimuraError::JsonParse {
            path: path.to_path_buf(),
            source,
        }
    })?;
    review_artifact_from_dto(dto)
}

pub fn build_review_packet(
    _repo_root: &Path,
    task: &TaskFile,
    review: &AcceptanceItem,
) -> Result<ReviewPacket> {
    let target = artifact_target(task)?;
    Ok(ReviewPacket {
        task_id: task.id.clone(),
        task_title: task.title.clone(),
        task_status: task.status,
        review_id: review.id.clone(),
        review_description: review.description.clone(),
        reviewer_profile: review.reviewer_profile.clone(),
        jj_change_id: target.jj_change_id,
        git_commit: target.git_commit,
        reviewed_refs: task.context.refs.clone(),
        context_guidance: task.context.guidance.clone(),
        planned_work: task.planned_work.clone(),
    })
}

pub fn verify_review_signoff(
    repo_root: &Path,
    config: &KimuraConfig,
    task: &TaskFile,
    review_id: &str,
    reviewer_profile: &str,
) -> Result<bool> {
    let path = artifact_path(repo_root, config, &task.id, review_id);
    if !path.exists() {
        return Ok(false);
    }
    let artifact = read_review_artifact(&path)?;
    let Some(review) = find_review(task, review_id) else {
        return Ok(false);
    };
    if !review.is_review() {
        return Ok(false);
    }
    let contract_digest = review_contract_digest(task, review)?;
    let secret_path = signing_secret_path()?;
    let secret = fs::read(&secret_path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", secret_path.display()),
        source,
    })?;
    let expected_signature = sign_artifact(&secret, &artifact)?;
    let signatures_match = artifact.signature.algorithm == ReviewSignatureAlgorithm::HmacSha256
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
        && !artifact.contract_digest.is_empty()
        && artifact.task_id == task.id
        && artifact.review_id == review_id
        && artifact.reviewer_profile == reviewer_profile
        && artifact.contract_digest == contract_digest
        && artifact.target.jj_change_id == current_change_id
        && artifact.verdict == ReviewVerdict::Pass
        && signatures_match)
}

pub fn create_signoff_artifact(
    repo_root: &Path,
    config: &KimuraConfig,
    task: &TaskFile,
    review: &AcceptanceItem,
    verdict: ReviewVerdict,
    summary: &str,
    reviewer_profile_override: Option<&str>,
) -> Result<SignoffResult> {
    let reviewer_profile = reviewer_profile_override
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .or_else(|| {
            if review.reviewer_profile.is_empty() {
                None
            } else {
                Some(review.reviewer_profile.clone())
            }
        })
        .unwrap_or_else(|| config.default_reviewer_profile.clone());
    let target = artifact_target(task)?;
    let contract_digest = review_contract_digest(task, review)?;
    let created_at = Utc::now().to_rfc3339();
    let mut artifact = ReviewArtifact {
        version: 1,
        task_id: task.id.clone(),
        review_id: review.id.clone(),
        reviewer_profile: reviewer_profile.clone(),
        contract_digest,
        target,
        reviewed_refs: task.context.refs.clone(),
        verdict,
        summary: summary.to_string(),
        created_at: created_at.clone(),
        signature: ReviewArtifactSignature {
            algorithm: ReviewSignatureAlgorithm::HmacSha256,
            value: String::new(),
        },
    };
    let secret_path = signing_secret_path()?;
    let secret = fs::read(&secret_path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", secret_path.display()),
        source,
    })?;
    artifact.signature.value = sign_artifact(&secret, &artifact)?;

    let path = if verdict == ReviewVerdict::Pass {
        artifact_path(repo_root, config, &task.id, &review.id)
    } else {
        fail_artifact_path(
            repo_root,
            config,
            &task.id,
            &review.id,
            &created_at_slug(&created_at),
        )
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    let dto = ReviewArtifactDto::from(&artifact);
    let rendered =
        serde_json::to_string_pretty(&dto).map_err(|source| KimuraError::JsonSerialize {
            context: format!("review artifact {}", path.display()),
            source,
        })?;
    fs::write(&path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;

    Ok(SignoffResult {
        task_id: task.id.clone(),
        task_title: task.title.clone(),
        task_status: task.status,
        review_id: review.id.clone(),
        review_description: review.description.clone(),
        verdict,
        reviewer_profile,
        jj_change_id: artifact.target.jj_change_id.clone(),
        git_commit: artifact.target.git_commit.clone(),
        reviewed_refs: artifact.reviewed_refs.clone(),
        context_guidance: task.context.guidance.clone(),
        planned_work: task.planned_work.clone(),
        summary: artifact.summary.clone(),
        created_at: artifact.created_at.clone(),
        artifact_path: path,
    })
}
