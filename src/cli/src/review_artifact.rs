/**
@module KIMURA.RUNTIME.ACCEPTANCE.REVIEW_ARTIFACTS
Persists and loads privileged approval artifacts while delegating signing and contract verification to the review-signing runtime.
*/
// @fileimplements KIMURA.RUNTIME.ACCEPTANCE.REVIEW_ARTIFACTS
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{KimuraError, Result};
use crate::model::{AcceptanceItem, KimuraConfig, ReviewVerdict, TaskFile};
use crate::review_signing::{create_signed_review_artifact, verify_review_artifact};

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

fn created_at_slug(created_at: &str) -> String {
    created_at
        .chars()
        .map(|ch| match ch {
            '0'..='9' | 'A'..='Z' | 'a'..='z' => ch,
            _ => '-',
        })
        .collect()
}

fn write_review_artifact(path: &Path, artifact: &ReviewArtifact) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    let dto = ReviewArtifactDto::from(artifact);
    let rendered =
        serde_json::to_string_pretty(&dto).map_err(|source| KimuraError::JsonSerialize {
            context: format!("review artifact {}", path.display()),
            source,
        })?;
    fs::write(path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    Ok(())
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
    verify_review_artifact(repo_root, task, review_id, reviewer_profile, &artifact)
}

pub fn create_signoff_artifact(
    repo_root: &Path,
    config: &KimuraConfig,
    task: &TaskFile,
    review: &AcceptanceItem,
    verdict: ReviewVerdict,
    summary: &str,
    reviewer_profile_override: Option<&str>,
) -> Result<PathBuf> {
    let artifact = create_signed_review_artifact(
        repo_root,
        config,
        task,
        review,
        verdict,
        summary,
        reviewer_profile_override,
    )?;

    let path = if verdict == ReviewVerdict::Pass {
        artifact_path(repo_root, config, &task.id, &review.id)
    } else {
        fail_artifact_path(
            repo_root,
            config,
            &task.id,
            &review.id,
            &created_at_slug(&artifact.created_at),
        )
    };
    write_review_artifact(&path, &artifact)?;

    Ok(path)
}
