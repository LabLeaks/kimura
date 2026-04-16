/**
@module KIMURA.RUNTIME.ACCEPTANCE.REVIEW_PACKET
Builds review packets and current VCS review targets for task-check review surfaces.
*/
// @fileimplements KIMURA.RUNTIME.ACCEPTANCE.REVIEW_PACKET
use std::path::{Path, PathBuf};

use crate::error::{Result, TaskStateError};
use crate::model::{AcceptanceItem, ReviewPacket, TaskFile};
use crate::vcs::{current_git_commit_if_available_in, current_jj_change_id_in};
use crate::workspace_discovery::workspace_root_for;

#[derive(Debug, Clone)]
pub(crate) struct ReviewTarget {
    pub jj_change_id: String,
    pub git_commit: String,
}

fn task_current_jj_change_id(task: &TaskFile) -> Result<String> {
    if task.jj.change_id.trim().is_empty() {
        return Err(TaskStateError::TaskMissingJjChange {
            task_id: task.id.clone(),
        }
        .into());
    }
    Ok(task.jj.change_id.clone())
}

fn task_workspace_root(repo_root: &Path, task: &TaskFile) -> Result<PathBuf> {
    if task.jj.workspace.trim().is_empty() {
        return Ok(repo_root.to_path_buf());
    }
    workspace_root_for(repo_root, &task.jj.workspace)
}

pub(crate) fn current_review_target(repo_root: &Path, task: &TaskFile) -> Result<ReviewTarget> {
    let _ = task_current_jj_change_id(task)?;
    let workspace_root = task_workspace_root(repo_root, task)?;
    Ok(ReviewTarget {
        jj_change_id: current_jj_change_id_in(&workspace_root)?,
        git_commit: current_git_commit_if_available_in(&workspace_root)?.unwrap_or_default(),
    })
}

pub fn build_review_packet(
    repo_root: &Path,
    task: &TaskFile,
    review: &AcceptanceItem,
) -> Result<ReviewPacket> {
    let target = current_review_target(repo_root, task)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acceptance_types::{AcceptanceItem, AcceptanceKind};
    use crate::task_types::{TaskContext, TaskLaunchConfig};
    use crate::vcs::{current_jj_change_id_in, init_new_jj_repo};
    use std::path::PathBuf;

    fn temp_jj_repo_root(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "kimura-review-packet-jj-{label}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system time should be after epoch")
                .as_nanos()
        ));
        std::fs::create_dir_all(&path).expect("failed to create temp review packet repo root");
        init_new_jj_repo(&path).expect("failed to init temp jj repo");
        path
    }

    fn review_task(change_id: &str) -> TaskFile {
        TaskFile {
            id: "1".to_string(),
            title: "review".to_string(),
            description: "task".to_string(),
            context: TaskContext::default(),
            work: TaskLaunchConfig::default(),
            review: TaskLaunchConfig::default(),
            jj: crate::task_types::JjBinding {
                change_id: change_id.to_string(),
                workspace: "default".to_string(),
            },
            ..TaskFile::default()
        }
    }

    fn review_item() -> AcceptanceItem {
        AcceptanceItem {
            id: "review".to_string(),
            item_type: AcceptanceKind::Review,
            description: "review".to_string(),
            command: String::new(),
            reviewer_profile: "maintainer".to_string(),
            status: crate::acceptance_types::AcceptanceStatus::Pending,
        }
    }

    #[test]
    fn review_packet_requires_bound_jj_change() {
        let repo_root = std::env::temp_dir();
        let task = review_task("");
        let error = build_review_packet(&repo_root, &task, &review_item())
            .expect_err("missing change should fail");
        assert!(format!("{error}").contains("task 1 has no recorded jj change"));
    }

    #[test]
    fn review_packet_refreshes_live_workspace_change_instead_of_cached_task_binding() {
        let repo_root = temp_jj_repo_root("live-change");
        let task = review_task("stale-change-id");
        let packet =
            build_review_packet(&repo_root, &task, &review_item()).expect("build review packet");
        assert_eq!(
            packet.jj_change_id,
            current_jj_change_id_in(&repo_root).expect("read current jj change")
        );
        assert_ne!(packet.jj_change_id, "stale-change-id");
    }

    #[test]
    fn review_packet_reads_current_git_commit_from_live_workspace_root() {
        let repo_root = temp_jj_repo_root("git-head");
        let output = std::process::Command::new("git")
            .current_dir(&repo_root)
            .env("GIT_AUTHOR_NAME", "Kimura Test")
            .env("GIT_AUTHOR_EMAIL", "kimura-test@example.com")
            .env("GIT_COMMITTER_NAME", "Kimura Test")
            .env("GIT_COMMITTER_EMAIL", "kimura-test@example.com")
            .args(["commit", "--allow-empty", "-m", "review target"])
            .output()
            .expect("run git commit");
        assert!(output.status.success());
        let expected_git_commit = std::process::Command::new("git")
            .current_dir(&repo_root)
            .args(["rev-parse", "--verify", "HEAD"])
            .output()
            .expect("run git rev-parse");
        assert!(expected_git_commit.status.success());
        let expected_git_commit = String::from_utf8_lossy(&expected_git_commit.stdout)
            .trim()
            .to_string();

        let task = review_task("change-123");
        let packet =
            build_review_packet(&repo_root, &task, &review_item()).expect("build review packet");
        assert_eq!(packet.git_commit, expected_git_commit);
    }
}
