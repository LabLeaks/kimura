/**
@module KIMURA.RUNTIME.ACCEPTANCE.REVIEW_SIGNING
Builds, signs, and verifies privileged review artifacts against the frozen review contract and current review target.
*/
// @fileimplements KIMURA.RUNTIME.ACCEPTANCE.REVIEW_SIGNING
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::error::{KimuraError, Result};
use crate::model::{AcceptanceItem, KimuraConfig, ReviewVerdict, TaskFile};
use crate::review_artifact::{
    ReviewArtifact, ReviewArtifactSignature, ReviewArtifactTarget, ReviewSignatureAlgorithm,
};
use crate::review_packet::{current_review_target, ReviewTarget};
use crate::state::kimura_state_root;

type HmacSha256 = Hmac<Sha256>;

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
struct ReviewArtifactTargetDto {
    jj_change_id: String,
    git_commit: String,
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

#[derive(Debug, Clone)]
struct ReviewArtifactExpectation {
    task_id: String,
    review_id: String,
    reviewer_profile: String,
    contract_digest: String,
    current_change_id: String,
    current_git_commit: String,
}

#[derive(Debug, Clone)]
struct ReviewSigningAuthority {
    secret: Vec<u8>,
}

impl From<&ReviewArtifactTarget> for ReviewArtifactTargetDto {
    fn from(value: &ReviewArtifactTarget) -> Self {
        Self {
            jj_change_id: value.jj_change_id.clone(),
            git_commit: value.git_commit.clone(),
        }
    }
}

pub(crate) fn review_signing_secret_path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("KIMURA_REVIEW_SIGNING_SECRET_PATH") {
        if path.is_empty() {
            return Err(KimuraError::ConfigShape(
                "empty KIMURA_REVIEW_SIGNING_SECRET_PATH".to_string(),
            ));
        }
        return Ok(PathBuf::from(path));
    }
    Ok(kimura_state_root()?.join("signoff-secret"))
}

impl ReviewSigningAuthority {
    fn load() -> Result<Self> {
        let secret_path = review_signing_secret_path()?;
        let secret = fs::read(&secret_path).map_err(|source| KimuraError::Io {
            context: format!("reading {}", secret_path.display()),
            source,
        })?;
        if secret.is_empty() {
            return Err(KimuraError::ConfigShape(format!(
                "empty review signing secret: {}",
                secret_path.display()
            )));
        }
        Ok(Self { secret })
    }

    fn available() -> Result<bool> {
        match Self::load() {
            Ok(_) => Ok(true),
            Err(KimuraError::Io { source, .. })
                if source.kind() == std::io::ErrorKind::NotFound =>
            {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }

    fn sign(&self, artifact: &ReviewArtifact) -> Result<String> {
        sign_artifact(&self.secret, artifact)
    }
}

pub(crate) fn signing_secret_available() -> Result<bool> {
    ReviewSigningAuthority::available()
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

fn artifact_target(target: ReviewTarget) -> ReviewArtifactTarget {
    ReviewArtifactTarget {
        jj_change_id: target.jj_change_id,
        git_commit: target.git_commit,
    }
}

fn resolve_reviewer_profile(
    config: &KimuraConfig,
    review: &AcceptanceItem,
    reviewer_profile_override: Option<&str>,
) -> String {
    reviewer_profile_override
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .or_else(|| {
            if review.reviewer_profile.is_empty() {
                None
            } else {
                Some(review.reviewer_profile.clone())
            }
        })
        .unwrap_or_else(|| config.default_reviewer_profile.clone())
}

fn review_artifact_expectation(
    repo_root: &Path,
    task: &TaskFile,
    review: &AcceptanceItem,
    reviewer_profile: &str,
) -> Result<ReviewArtifactExpectation> {
    let target = current_review_target(repo_root, task)?;
    Ok(ReviewArtifactExpectation {
        task_id: task.id.clone(),
        review_id: review.id.clone(),
        reviewer_profile: reviewer_profile.to_string(),
        contract_digest: review_contract_digest(task, review)?,
        current_change_id: target.jj_change_id,
        current_git_commit: target.git_commit,
    })
}

fn build_unsigned_review_artifact(
    repo_root: &Path,
    task: &TaskFile,
    review: &AcceptanceItem,
    reviewer_profile: &str,
    verdict: ReviewVerdict,
    summary: &str,
) -> Result<ReviewArtifact> {
    let target = current_review_target(repo_root, task)?;
    Ok(ReviewArtifact {
        version: 1,
        task_id: task.id.clone(),
        review_id: review.id.clone(),
        reviewer_profile: reviewer_profile.to_string(),
        contract_digest: review_contract_digest(task, review)?,
        target: artifact_target(target),
        reviewed_refs: task.context.refs.clone(),
        verdict,
        summary: summary.to_string(),
        created_at: Utc::now().to_rfc3339(),
        signature: ReviewArtifactSignature {
            algorithm: ReviewSignatureAlgorithm::HmacSha256,
            value: String::new(),
        },
    })
}

fn artifact_is_complete(artifact: &ReviewArtifact) -> bool {
    artifact.version == 1
        && !artifact.target.jj_change_id.is_empty()
        && !artifact.summary.is_empty()
        && !artifact.created_at.is_empty()
        && !artifact.contract_digest.is_empty()
}

fn artifact_matches_expectation(
    artifact: &ReviewArtifact,
    expectation: &ReviewArtifactExpectation,
    authority: &ReviewSigningAuthority,
) -> Result<bool> {
    let signatures_match = artifact.signature.algorithm == ReviewSignatureAlgorithm::HmacSha256
        && artifact.signature.value == authority.sign(artifact)?;
    Ok(artifact_is_complete(artifact)
        && artifact.task_id == expectation.task_id
        && artifact.review_id == expectation.review_id
        && artifact.reviewer_profile == expectation.reviewer_profile
        && artifact.contract_digest == expectation.contract_digest
        && artifact.target.jj_change_id == expectation.current_change_id
        && artifact.target.git_commit == expectation.current_git_commit
        && artifact.verdict == ReviewVerdict::Pass
        && signatures_match)
}

fn find_review<'a>(task: &'a TaskFile, review_id: &str) -> Option<&'a AcceptanceItem> {
    task.acceptance.iter().find(|item| item.id == review_id)
}

pub(crate) fn verify_review_artifact(
    repo_root: &Path,
    task: &TaskFile,
    review_id: &str,
    reviewer_profile: &str,
    artifact: &ReviewArtifact,
) -> Result<bool> {
    let Some(review) = find_review(task, review_id) else {
        return Ok(false);
    };
    if !review.is_review() {
        return Ok(false);
    }
    let expectation = review_artifact_expectation(repo_root, task, review, reviewer_profile)?;
    let authority = ReviewSigningAuthority::load()?;
    artifact_matches_expectation(artifact, &expectation, &authority)
}

pub(crate) fn create_signed_review_artifact(
    repo_root: &Path,
    config: &KimuraConfig,
    task: &TaskFile,
    review: &AcceptanceItem,
    verdict: ReviewVerdict,
    summary: &str,
    reviewer_profile_override: Option<&str>,
) -> Result<ReviewArtifact> {
    let reviewer_profile = resolve_reviewer_profile(config, review, reviewer_profile_override);
    let mut artifact = build_unsigned_review_artifact(
        repo_root,
        task,
        review,
        &reviewer_profile,
        verdict,
        summary,
    )?;
    let authority = ReviewSigningAuthority::load()?;
    artifact.signature.value = authority.sign(&artifact)?;
    Ok(artifact)
}
