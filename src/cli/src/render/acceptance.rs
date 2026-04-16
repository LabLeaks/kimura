/**
@module KIMURA.EDGE.RENDER.ACCEPTANCE
Renders task check, accept, and review-packet outputs from acceptance read models.
*/
// @fileimplements KIMURA.EDGE.RENDER.ACCEPTANCE
use crate::model::{AcceptResult, CheckResult, ReviewPacket};

pub fn render_check_result(result: &CheckResult) -> String {
    let mut lines = vec![
        format!("Task check result: {}", result.task_id),
        format!(
            "Ready to accept: {}",
            if result.ready_to_accept { "yes" } else { "no" }
        ),
        "Checks:".to_string(),
    ];
    if result.passed_checks.is_empty() && result.failed_checks.is_empty() {
        lines.push("- none".to_string());
    } else {
        for id in &result.passed_checks {
            lines.push(format!("- passed: {id}"));
        }
        for id in &result.failed_checks {
            lines.push(format!("- failed: {id}"));
            if let Some(detail) = result
                .failed_check_details
                .iter()
                .find(|detail| detail.id == *id && !detail.reason.is_empty())
            {
                lines.push(format!("  reason: {}", detail.reason));
            }
        }
    }

    if !result.attested_reviews.is_empty() {
        lines.push("Attested reviews:".to_string());
        for id in &result.attested_reviews {
            lines.push(format!("- {id}"));
        }
    }

    if !result.pending_reviews.is_empty() {
        lines.push("Pending privileged approval:".to_string());
        for id in &result.pending_reviews {
            lines.push(format!("- {id}"));
        }
    }

    if let Some(path) = &result.revision_packet_path {
        lines.push(format!("Revision packet: {path}"));
    }

    if !result.check_packets.is_empty() {
        lines.push("Check packets:".to_string());
        for packet in &result.check_packets {
            lines.push(String::new());
            lines.push(render_review_packet(packet));
        }
    }

    lines.join("\n")
}

pub fn render_accept_result(result: &AcceptResult) -> String {
    let mut lines = vec![
        format!("Task accept result: {}", result.task_id),
        format!("Accepted: {}", if result.accepted { "yes" } else { "no" }),
    ];

    if !result.note.is_empty() {
        lines.push(format!("Accept note: {}", result.note));
    }

    if result.check_required {
        lines.push("Task check required: rerun `kimura task check` before accepting.".to_string());
    }
    if result.stale_check {
        lines.push(
            "Checked task state is stale: rerun `kimura task check` before accepting.".to_string(),
        );
    }

    lines.push("Checks:".to_string());
    if result.passed_checks.is_empty() && result.failed_checks.is_empty() {
        lines.push("- none".to_string());
    } else {
        for id in &result.passed_checks {
            lines.push(format!("- passed: {id}"));
        }
        for id in &result.failed_checks {
            lines.push(format!("- failed: {id}"));
        }
    }

    if !result.pending_reviews.is_empty() {
        lines.push("Missing privileged approvals:".to_string());
        for id in &result.pending_reviews {
            lines.push(format!("- {id}"));
        }
    }

    lines.join("\n")
}

pub fn render_review_packet(result: &ReviewPacket) -> String {
    let mut lines = vec![
        format!("Task check packet: {}", result.task_id),
        format!("Task: {} {}", result.task_id, result.task_title),
        format!("Task status: {}", result.task_status),
        format!("Review: {}", result.review_id),
        format!(
            "Review description: {}",
            if result.review_description.is_empty() {
                "(none)"
            } else {
                &result.review_description
            }
        ),
        format!("Reviewer profile: {}", result.reviewer_profile),
        format!("JJ change: {}", result.jj_change_id),
        format!(
            "Git commit: {}",
            if result.git_commit.is_empty() {
                "(none)"
            } else {
                &result.git_commit
            }
        ),
        "Reviewed refs:".to_string(),
    ];
    if result.reviewed_refs.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &result.reviewed_refs {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Context guidance:".to_string());
    if result.context_guidance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &result.context_guidance {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Planned work:".to_string());
    if result.planned_work.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &result.planned_work {
            lines.push(format!("- {item}"));
        }
    }
    lines.join("\n")
}
