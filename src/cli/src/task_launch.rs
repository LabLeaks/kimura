/*
@module KIMURA.RUNTIME.TASK_LAUNCH
Will own shared `task work` and `task review` orchestration by establishing task context and then launching a configured preset or explicit custom command inside that context.
*/
// @fileimplements KIMURA.RUNTIME.TASK_LAUNCH
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::load_repo_config;
use crate::error::{Result, TaskStateError};
use crate::local_types::TaskStartResult;
use crate::presets;
use crate::review_packet::build_review_packet;
use crate::shell::program_shell;
use crate::task_launch_types::{
    SpawnedLaunchCommand, TaskLaunchAction, TaskLaunchKind, TaskLaunchResult, TaskLaunchSurface,
};
use crate::task_store::load_task;
use crate::vcs::jj_diff_git_in;
use crate::workspace_discovery::current_workspace_name;
use crate::workspace_lifecycle::{start_task, task_launch_target};

#[derive(Debug, Clone)]
struct ResolvedTaskEnvironmentPolicy {
    name: String,
    capability_classes: Vec<String>,
    read_only_paths: Vec<PathBuf>,
    writable_paths: Vec<PathBuf>,
}

fn resolve_policy_paths(repo_root: &Path, paths: &[String]) -> Vec<PathBuf> {
    paths
        .iter()
        .filter(|path| !path.trim().is_empty())
        .map(|path| {
            let path = PathBuf::from(path);
            if path.is_absolute() {
                path
            } else {
                repo_root.join(path)
            }
        })
        .collect()
}

fn configured_launch<'a>(
    task_id: &str,
    surface: TaskLaunchSurface,
    config: &'a crate::task_types::TaskLaunchConfig,
) -> Result<&'a crate::task_types::TaskLaunchConfig> {
    if config.is_configured() {
        Ok(config)
    } else {
        Err(match surface {
            TaskLaunchSurface::Work => TaskStateError::TaskWorkNotConfigured {
                task_id: task_id.to_string(),
            },
            TaskLaunchSurface::Review => TaskStateError::TaskReviewNotConfigured {
                task_id: task_id.to_string(),
            },
        }
        .into())
    }
}

fn resolve_launch_target(repo_root: &Path, task_id: &str) -> Result<TaskStartResult> {
    let task = load_task(repo_root, task_id)?;
    if task.jj.workspace.trim().is_empty() {
        let config = load_repo_config(repo_root)?;
        return start_task(repo_root, &config, &current_workspace_name()?, task_id);
    }
    task_launch_target(repo_root, task_id)
}

fn review_context_dir(repo_root: &Path, task_id: &str) -> PathBuf {
    repo_root.join(".kimura").join("reviews").join(task_id)
}

fn work_context_dir(repo_root: &Path, task_id: &str) -> PathBuf {
    repo_root.join(".kimura").join("work").join(task_id)
}

fn work_wire_audit_path(repo_root: &Path, task_id: &str) -> PathBuf {
    work_context_dir(repo_root, task_id).join("wire-audit.jsonl")
}

fn revision_packet_path(repo_root: &Path, task_id: &str) -> PathBuf {
    work_context_dir(repo_root, task_id).join("revision-packet.txt")
}

fn render_work_packet_text(task: &crate::model::TaskFile) -> String {
    let mut lines = vec![
        format!("Task execution packet: {}", task.id),
        format!("Task: {} {}", task.id, task.title),
        format!("Task status: {}", task.status),
        format!("Task file: {}", task.path.display()),
        format!("Workspace: {}", task.jj.workspace),
    ];
    if !task.jj.change_id.is_empty() {
        lines.push(format!("Change: {}", task.jj.change_id));
    }
    lines.push("Description:".to_string());
    if task.description.trim().is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.push(format!("- {}", task.description.trim()));
    }
    lines.push("Planned work:".to_string());
    if task.planned_work.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.extend(task.planned_work.iter().map(|item| format!("- {item}")));
    }
    lines.push("Context refs:".to_string());
    if task.context.refs.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.extend(task.context.refs.iter().map(|item| format!("- {item}")));
    }
    lines.push("Context guidance:".to_string());
    if task.context.guidance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.extend(task.context.guidance.iter().map(|item| format!("- {item}")));
    }
    lines.push("Acceptance contract:".to_string());
    if task.acceptance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        lines.extend(task.acceptance.iter().map(|item| {
            let detail = if !item.command.is_empty() {
                format!(" command={}", item.command)
            } else if !item.reviewer_profile.is_empty() {
                format!(" reviewer={}", item.reviewer_profile)
            } else {
                String::new()
            };
            format!(
                "- [{}] {}: {}{} status={}",
                item.kind(),
                item.id,
                item.description,
                detail,
                item.status
            )
        }));
    }
    lines.join("\n")
}

fn render_review_packet_text(
    packet: &crate::model::ReviewPacket,
    work_wire_audit_path: Option<&Path>,
) -> String {
    let mut lines = vec![
        format!("Task review packet: {}", packet.task_id),
        format!("Task: {} {}", packet.task_id, packet.task_title),
        format!("Task status: {}", packet.task_status),
        format!("Review: {}", packet.review_id),
        format!(
            "Review description: {}",
            if packet.review_description.is_empty() {
                "(none)"
            } else {
                &packet.review_description
            }
        ),
        format!("Reviewer profile: {}", packet.reviewer_profile),
        format!("JJ change: {}", packet.jj_change_id),
        format!(
            "Git commit: {}",
            if packet.git_commit.is_empty() {
                "(none)"
            } else {
                &packet.git_commit
            }
        ),
        "Reviewed refs:".to_string(),
    ];
    if packet.reviewed_refs.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &packet.reviewed_refs {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Context guidance:".to_string());
    if packet.context_guidance.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &packet.context_guidance {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Planned work:".to_string());
    if packet.planned_work.is_empty() {
        lines.push("- (none)".to_string());
    } else {
        for item in &packet.planned_work {
            lines.push(format!("- {item}"));
        }
    }
    lines.push("Work wire audit:".to_string());
    match work_wire_audit_path {
        Some(path) => {
            lines.push(format!("- {}", path.display()));
            lines.push(
                "- Use this local app-server wire audit as the canonical process-evidence trail for required tool use."
                    .to_string(),
            );
        }
        None => lines.push("- (none)".to_string()),
    }
    lines.join("\n")
}

fn render_review_packets(
    repo_root: &Path,
    task: &crate::model::TaskFile,
    work_wire_audit_path: Option<&Path>,
) -> Result<String> {
    let mut rendered = Vec::new();
    for review in task.acceptance.iter().filter(|item| item.is_review()) {
        rendered.push(render_review_packet_text(
            &build_review_packet(repo_root, task, review)?,
            work_wire_audit_path,
        ));
    }

    if rendered.is_empty() {
        return Ok(format!(
            "Task review packet: {}\nTask: {} {}\nTask status: {}\nReview items:\n- (none configured)\nContext guidance:\n{}\nPlanned work:\n{}\n{}",
            task.id,
            task.id,
            task.title,
            task.status,
            if task.context.guidance.is_empty() {
                "- (none)".to_string()
            } else {
                task.context
                    .guidance
                    .iter()
                    .map(|item| format!("- {item}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            },
            if task.planned_work.is_empty() {
                "- (none)".to_string()
            } else {
                task.planned_work
                    .iter()
                    .map(|item| format!("- {item}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            },
            match work_wire_audit_path {
                Some(path) => format!(
                    "Work wire audit:\n- {}\n- Use this local app-server wire audit as the canonical process-evidence trail for required tool use.",
                    path.display()
                ),
                None => "Work wire audit:\n- (none)".to_string(),
            }
        ));
    }

    Ok(rendered.join("\n\n---\n\n"))
}

fn materialize_review_context(
    repo_root: &Path,
    activation: &TaskStartResult,
) -> Result<Vec<(String, String)>> {
    let context_dir = review_context_dir(repo_root, &activation.task.id);
    fs::create_dir_all(&context_dir).map_err(|source| crate::error::KimuraError::Io {
        context: format!("creating {}", context_dir.display()),
        source,
    })?;

    let packet_path = context_dir.join("review-packet.txt");
    let diff_path = context_dir.join("review-diff.patch");
    let work_wire_audit = work_wire_audit_path(repo_root, &activation.task.id);
    fs::write(
        &packet_path,
        render_review_packets(
            repo_root,
            &activation.task,
            work_wire_audit
                .is_file()
                .then_some(work_wire_audit.as_path()),
        )?,
    )
    .map_err(|source| crate::error::KimuraError::Io {
        context: format!("writing {}", packet_path.display()),
        source,
    })?;
    fs::write(&diff_path, jj_diff_git_in(&activation.workspace_root)?).map_err(|source| {
        crate::error::KimuraError::Io {
            context: format!("writing {}", diff_path.display()),
            source,
        }
    })?;

    let mut env = vec![
        (
            "KIMURA_REVIEW_PACKET_PATH".to_string(),
            packet_path.display().to_string(),
        ),
        (
            "KIMURA_REVIEW_DIFF_PATH".to_string(),
            diff_path.display().to_string(),
        ),
    ];
    if work_wire_audit.is_file() {
        env.push((
            "KIMURA_WORK_WIRE_AUDIT_PATH".to_string(),
            work_wire_audit.display().to_string(),
        ));
    }

    Ok(env)
}

fn materialize_work_context(
    repo_root: &Path,
    activation: &TaskStartResult,
) -> Result<Vec<(String, String)>> {
    let context_dir = work_context_dir(repo_root, &activation.task.id);
    fs::create_dir_all(&context_dir).map_err(|source| crate::error::KimuraError::Io {
        context: format!("creating {}", context_dir.display()),
        source,
    })?;

    let packet_path = context_dir.join("execution-packet.txt");
    fs::write(&packet_path, render_work_packet_text(&activation.task)).map_err(|source| {
        crate::error::KimuraError::Io {
            context: format!("writing {}", packet_path.display()),
            source,
        }
    })?;

    let mut env = vec![(
        "KIMURA_WORK_PACKET_PATH".to_string(),
        packet_path.display().to_string(),
    )];

    let revision_path = revision_packet_path(repo_root, &activation.task.id);
    if revision_path.is_file() {
        env.push((
            "KIMURA_REVISION_PACKET_PATH".to_string(),
            revision_path.display().to_string(),
        ));
    }

    Ok(env)
}

fn task_launch_env(
    repo_root: &Path,
    surface: TaskLaunchSurface,
    activation: &TaskStartResult,
    task_environment_policy: Option<&ResolvedTaskEnvironmentPolicy>,
) -> Result<Vec<(String, String)>> {
    let mut env = vec![
        (
            "KIMURA_WORKSPACE_NAME".to_string(),
            activation.task.jj.workspace.clone(),
        ),
        (
            "KIMURA_SESSION_ID".to_string(),
            activation.session_id.clone(),
        ),
        ("KIMURA_TASK_ID".to_string(), activation.task.id.clone()),
        (
            "KIMURA_REPO_ROOT".to_string(),
            repo_root.display().to_string(),
        ),
        (
            "KIMURA_LAUNCH_SURFACE".to_string(),
            surface.as_str().to_string(),
        ),
        (
            "KIMURA_TASK_WORKSPACE_ROOT".to_string(),
            activation.workspace_root.display().to_string(),
        ),
    ];
    if let Some(policy) = task_environment_policy {
        env.push((
            "KIMURA_TASK_ENVIRONMENT_POLICY".to_string(),
            policy.name.clone(),
        ));
        env.push((
            "KIMURA_TASK_ENVIRONMENT_CAPABILITY_CLASSES".to_string(),
            policy.capability_classes.join(","),
        ));
        if !policy.read_only_paths.is_empty() {
            env.push((
                "KIMURA_TASK_ENVIRONMENT_READ_ONLY_PATHS".to_string(),
                std::env::join_paths(&policy.read_only_paths)
                    .map_err(|source| crate::error::KimuraError::Io {
                        context: "joining task environment read-only paths".to_string(),
                        source: std::io::Error::new(std::io::ErrorKind::InvalidInput, source),
                    })?
                    .into_string()
                    .map_err(|_| {
                        crate::error::KimuraError::ConfigShape(
                            "non-utf8 task environment read-only paths".to_string(),
                        )
                    })?,
            ));
        }
        if !policy.writable_paths.is_empty() {
            env.push((
                "KIMURA_TASK_ENVIRONMENT_WRITABLE_PATHS".to_string(),
                std::env::join_paths(&policy.writable_paths)
                    .map_err(|source| crate::error::KimuraError::Io {
                        context: "joining task environment writable paths".to_string(),
                        source: std::io::Error::new(std::io::ErrorKind::InvalidInput, source),
                    })?
                    .into_string()
                    .map_err(|_| {
                        crate::error::KimuraError::ConfigShape(
                            "non-utf8 task environment writable paths".to_string(),
                        )
                    })?,
            ));
        }
    }
    match surface {
        TaskLaunchSurface::Work => {
            env.extend(materialize_work_context(repo_root, activation)?);
        }
        TaskLaunchSurface::Review => {
            env.extend(materialize_review_context(repo_root, activation)?);
        }
    }
    Ok(env)
}

fn prepare_custom_command_launch(
    surface: TaskLaunchSurface,
    activation: TaskStartResult,
    env: Vec<(String, String)>,
    command: &str,
) -> TaskLaunchResult {
    let command = SpawnedLaunchCommand {
        program: program_shell(),
        args: vec!["-lc".to_string(), command.to_string()],
        cwd: activation.workspace_root.clone(),
        env,
    };
    TaskLaunchResult {
        surface,
        activation,
        launch: TaskLaunchKind::Command,
        action: TaskLaunchAction::SpawnCommand(command),
    }
}

fn resolve_task_environment_policy(
    repo_root: &Path,
    task_id: &str,
    surface: TaskLaunchSurface,
    config: &crate::task_types::TaskLaunchConfig,
    repo_config: &crate::model::KimuraConfig,
) -> Result<Option<ResolvedTaskEnvironmentPolicy>> {
    let name = config.task_environment_policy.trim();
    if name.is_empty() {
        return Ok(None);
    }

    let policy = repo_config
        .task_environment_policies
        .get(name)
        .ok_or_else(|| {
            crate::error::KimuraError::ConfigShape(format!(
                "task {task_id} {surface} launch references unknown task environment policy `{name}`",
                surface = surface.as_str()
            ))
        })?;
    Ok(Some(ResolvedTaskEnvironmentPolicy {
        name: name.to_string(),
        capability_classes: policy.capability_classes.clone(),
        read_only_paths: resolve_policy_paths(repo_root, &policy.read_only_paths),
        writable_paths: resolve_policy_paths(repo_root, &policy.writable_paths),
    }))
}

fn launch_surface(
    repo_root: &Path,
    task_id: &str,
    surface: TaskLaunchSurface,
) -> Result<TaskLaunchResult> {
    let repo_config = load_repo_config(repo_root)?;
    let task = load_task(repo_root, task_id)?;
    let config = match surface {
        TaskLaunchSurface::Work => configured_launch(task_id, surface, &task.work)?,
        TaskLaunchSurface::Review => configured_launch(task_id, surface, &task.review)?,
    };
    let task_environment_policy =
        resolve_task_environment_policy(repo_root, task_id, surface, config, &repo_config)?;
    let activation = resolve_launch_target(repo_root, task_id)?;
    let env = task_launch_env(
        repo_root,
        surface,
        &activation,
        task_environment_policy.as_ref(),
    )?;

    if !config.preset.trim().is_empty() {
        return presets::prepare_preset_launch(surface, &config.preset, activation, env);
    }

    if !config.command.trim().is_empty() {
        return Ok(prepare_custom_command_launch(
            surface,
            activation,
            env,
            &config.command,
        ));
    }

    Err(match surface {
        TaskLaunchSurface::Work => TaskStateError::TaskWorkNotConfigured {
            task_id: task_id.to_string(),
        },
        TaskLaunchSurface::Review => TaskStateError::TaskReviewNotConfigured {
            task_id: task_id.to_string(),
        },
    }
    .into())
}

pub(crate) fn task_work(repo_root: &Path, task_id: &str) -> Result<TaskLaunchResult> {
    launch_surface(repo_root, task_id, TaskLaunchSurface::Work)
}

pub(crate) fn task_review(repo_root: &Path, task_id: &str) -> Result<TaskLaunchResult> {
    launch_surface(repo_root, task_id, TaskLaunchSurface::Review)
}
