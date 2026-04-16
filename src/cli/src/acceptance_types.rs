/**
@module KIMURA.RUNTIME.ACCEPTANCE.TYPES
Defines acceptance-domain result and contract item types shared between acceptance logic and rendering.
*/
// @fileimplements KIMURA.RUNTIME.ACCEPTANCE.TYPES
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::task_types::TaskStatus;

#[derive(Debug, Clone, Default)]
pub struct AcceptanceItem {
    pub id: String,
    pub item_type: AcceptanceKind,
    pub description: String,
    pub command: String,
    pub reviewer_profile: String,
    pub status: AcceptanceStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AcceptanceKind {
    #[default]
    #[serde(rename = "check")]
    Check,
    #[serde(rename = "review")]
    Review,
}

impl AcceptanceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Review => "review",
        }
    }
}

impl fmt::Display for AcceptanceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AcceptanceStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "passed")]
    Passed,
    #[serde(rename = "failed")]
    Failed,
}

impl AcceptanceStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Passed => "passed",
            Self::Failed => "failed",
        }
    }
}

impl fmt::Display for AcceptanceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AcceptanceItem {
    pub fn kind(&self) -> AcceptanceKind {
        self.item_type
    }

    pub fn is_check(&self) -> bool {
        self.kind() == AcceptanceKind::Check
    }

    pub fn is_review(&self) -> bool {
        self.kind() == AcceptanceKind::Review
    }
}

#[derive(Debug, Clone)]
pub struct FailedCheck {
    pub id: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct CheckResult {
    pub task_id: String,
    pub passed_checks: Vec<String>,
    pub failed_checks: Vec<String>,
    pub failed_check_details: Vec<FailedCheck>,
    pub attested_reviews: Vec<String>,
    pub pending_reviews: Vec<String>,
    pub check_packets: Vec<ReviewPacket>,
    pub ready_to_accept: bool,
    pub revision_packet_path: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AcceptResult {
    pub task_id: String,
    pub accepted: bool,
    pub note: String,
    pub passed_checks: Vec<String>,
    pub failed_checks: Vec<String>,
    pub pending_reviews: Vec<String>,
    pub check_required: bool,
    pub stale_check: bool,
}

#[derive(Debug, Clone)]
pub struct ReviewPacket {
    pub task_id: String,
    pub task_title: String,
    pub task_status: TaskStatus,
    pub review_id: String,
    pub review_description: String,
    pub reviewer_profile: String,
    pub jj_change_id: String,
    pub git_commit: String,
    pub reviewed_refs: Vec<String>,
    pub context_guidance: Vec<String>,
    pub planned_work: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ReviewVerdict {
    #[default]
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "fail")]
    Fail,
}

impl ReviewVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
        }
    }
}

impl fmt::Display for ReviewVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
