use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::acceptance::close_task;
use crate::audit::create_audit_artifact;
use crate::config::{find_repo_root, load_repo_config};
use crate::error::{Result, TaskStateError, TjjError, UsageError};
use crate::lease::clear_lease_state;
use crate::local::{clear_local_state, local_state_path};
use crate::render::{
    render_audit_result, render_cancel_result, render_close_result, render_execution_brief,
    render_task_show, render_task_status,
};
use crate::task::{
    apply_template, archive_task_file, create_task_file, delete_task_file, find_task_path_by_id,
    next_task_id, parse_task_file, task_has_execution_history, write_task_file,
};
use crate::template::{default_template_path, resolve_template_ref};
use crate::vcs::current_jj_change_id;
use crate::workspace::{
    current_workspace_name, read_workspace_task_id, workspace_state_path, write_workspace_task_id,
};
use crate::usage::print_usage;

fn resolve_task_path(repo_root: &Path, task_id: &str) -> Result<PathBuf> {
    let config = load_repo_config(repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    find_task_path_by_id(&tasks_dir, task_id)
}

fn clear_task_runtime_bindings(repo_root: &Path, task_id: &str) -> Result<Vec<String>> {
    let workspaces_dir = repo_root.join(".tjj").join("workspaces");
    let mut cleared = Vec::new();
    let Ok(entries) = fs::read_dir(&workspaces_dir) else {
        return Ok(cleared);
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        let Some(workspace_name) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        if read_workspace_task_id(&path) != task_id {
            continue;
        }

        write_workspace_task_id(&path, "")?;
        clear_lease_state(&crate::lease::lease_state_path(repo_root, workspace_name))?;
        clear_local_state(&local_state_path(repo_root, workspace_name))?;
        cleared.push(workspace_name.to_string());
    }

    cleared.sort();
    Ok(cleared)
}

#[derive(Default)]
struct TaskCreateArgs {
    title_parts: Vec<String>,
    explicit_title: Option<String>,
    parent_task: Option<String>,
    no_parent: bool,
    template_path: Option<PathBuf>,
}

impl TaskCreateArgs {
    fn parse(args: &[String], repo_root: &Path, config: &crate::model::TjjConfig) -> Result<Self> {
        let mut parsed = Self::default();
        let mut idx = 0usize;
        while idx < args.len() {
            match args[idx].as_str() {
                flag if flag.starts_with("--template=") => {
                    let raw_path = flag.trim_start_matches("--template=");
                    if raw_path.is_empty() {
                        return Err(UsageError::MissingFlagValue { flag: "--template" }.into());
                    }
                    parsed.template_path = Some(resolve_template_ref(repo_root, config, raw_path));
                    idx += 1;
                }
                "--title" => {
                    let Some(value) = args.get(idx + 1) else {
                        return Err(UsageError::MissingFlagValue { flag: "--title" }.into());
                    };
                    parsed.explicit_title = Some(value.clone());
                    idx += 2;
                }
                "--template" => {
                    let Some(value) = args.get(idx + 1) else {
                        return Err(UsageError::MissingFlagValue { flag: "--template" }.into());
                    };
                    parsed.template_path = Some(resolve_template_ref(repo_root, config, value));
                    idx += 2;
                }
                "--parent" => {
                    let Some(value) = args.get(idx + 1) else {
                        return Err(UsageError::MissingFlagValue { flag: "--parent" }.into());
                    };
                    parsed.parent_task = Some(value.clone());
                    idx += 2;
                }
                "--no-parent" => {
                    parsed.no_parent = true;
                    idx += 1;
                }
                other => {
                    if other.starts_with("--") {
                        return Err(UsageError::InvalidCreateFlag {
                            flag: other.to_string(),
                        }
                        .into());
                    }
                    parsed.title_parts.push(other.to_string());
                    idx += 1;
                }
            }
        }

        if parsed.explicit_title.is_some() && !parsed.title_parts.is_empty() {
            return Err(UsageError::InvalidCreateFlag {
                flag: parsed.title_parts[0].clone(),
            }
            .into());
        }

        Ok(parsed)
    }

    fn title(&self) -> Result<String> {
        let title = self
            .explicit_title
            .clone()
            .unwrap_or_else(|| self.title_parts.join(" "));
        if title.trim().is_empty() {
            return Err(UsageError::TaskCreateRequiresTitle.into());
        }
        Ok(title.trim().to_string())
    }
}

#[derive(Default)]
struct TaskCloseArgs {
    task_id: Option<String>,
    note: String,
}

impl TaskCloseArgs {
    fn parse(args: &[String]) -> Result<Self> {
        let Some(task_id) = args.first() else {
            return Err(UsageError::RequiresOneTaskId {
                command: "task close",
            }
            .into());
        };
        let mut parsed = Self {
            task_id: Some(task_id.clone()),
            note: String::new(),
        };
        let mut idx = 1usize;
        while idx < args.len() {
            match args[idx].as_str() {
                "--note" => {
                    let Some(value) = args.get(idx + 1) else {
                        return Err(UsageError::MissingFlagValue { flag: "--note" }.into());
                    };
                    parsed.note = value.clone();
                    idx += 2;
                }
                other => {
                    return Err(UsageError::InvalidCloseFlag {
                        flag: other.to_string(),
                    }
                    .into())
                }
            }
        }
        Ok(parsed)
    }
}

#[derive(Default)]
struct TaskCancelArgs {
    task_id: Option<String>,
    no_archive: bool,
}

impl TaskCancelArgs {
    fn parse(args: &[String]) -> Result<Self> {
        let mut parsed = Self::default();
        for arg in args {
            match arg.as_str() {
                "--no-archive" => parsed.no_archive = true,
                other if other.starts_with("--") => {
                    return Err(UsageError::InvalidCancelFlag {
                        flag: other.to_string(),
                    }
                    .into())
                }
                other => {
                    if parsed.task_id.is_some() {
                        return Err(UsageError::RequiresOneTaskId {
                            command: "task cancel",
                        }
                        .into());
                    }
                    parsed.task_id = Some(other.to_string());
                }
            }
        }

        if parsed.task_id.is_none() {
            return Err(UsageError::RequiresOneTaskId {
                command: "task cancel",
            }
            .into());
        }

        Ok(parsed)
    }
}

struct TaskAuditArgs {
    task_id: String,
    acceptance_id: String,
    summary: String,
    verdict: String,
    auditor_profile: Option<String>,
}

impl TaskAuditArgs {
    fn parse(args: &[String]) -> Result<Self> {
        if args.len() < 2 {
            return Err(UsageError::TaskAuditRequiresIds.into());
        }
        let mut parsed = Self {
            task_id: args[0].clone(),
            acceptance_id: args[1].clone(),
            summary: String::new(),
            verdict: "pass".to_string(),
            auditor_profile: None,
        };

        let mut idx = 2usize;
        while idx < args.len() {
            match args[idx].as_str() {
                "--summary" => {
                    let Some(value) = args.get(idx + 1) else {
                        return Err(UsageError::MissingFlagValue { flag: "--summary" }.into());
                    };
                    parsed.summary = value.clone();
                    idx += 2;
                }
                "--verdict" => {
                    let Some(value) = args.get(idx + 1) else {
                        return Err(UsageError::MissingFlagValue { flag: "--verdict" }.into());
                    };
                    parsed.verdict = value.clone();
                    idx += 2;
                }
                "--auditor-profile" => {
                    let Some(value) = args.get(idx + 1) else {
                        return Err(UsageError::MissingFlagValue {
                            flag: "--auditor-profile",
                        }
                        .into());
                    };
                    parsed.auditor_profile = Some(value.clone());
                    idx += 2;
                }
                other => {
                    return Err(UsageError::InvalidAuditFlag {
                        flag: other.to_string(),
                    }
                    .into())
                }
            }
        }

        if parsed.summary.trim().is_empty() {
            return Err(UsageError::TaskAuditRequiresSummary.into());
        }
        if parsed.verdict != "pass" && parsed.verdict != "fail" {
            return Err(UsageError::InvalidVerdict {
                value: parsed.verdict.clone(),
            }
            .into());
        }

        Ok(parsed)
    }
}

fn run_create(args: &[String]) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    fs::create_dir_all(&tasks_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", tasks_dir.display()),
        source,
    })?;

    let workspace_name = current_workspace_name();
    let active_task = read_workspace_task_id(&workspace_state_path(&repo_root, &workspace_name));
    let parsed = TaskCreateArgs::parse(args, &repo_root, &config)?;
    let title = parsed.title()?;

    let parent_task = if parsed.no_parent {
        String::new()
    } else if let Some(parent) = parsed.parent_task {
        parent
    } else if active_task.is_empty() {
        String::new()
    } else {
        active_task
    };

    let task_id = next_task_id(&repo_root, &tasks_dir)?;
    let task_path = tasks_dir.join(format!("{task_id}.toml"));
    let mut task = create_task_file(
        task_path.clone(),
        task_id.clone(),
        title.clone(),
        parent_task,
        &config,
    );

    let default_template = default_template_path(&repo_root, &config);
    if default_template.exists() {
        let template = parse_task_file(&default_template)?;
        apply_template(&mut task, &template);
    }
    if let Some(path) = parsed.template_path {
        if path != default_template {
            let template = parse_task_file(&path)?;
            apply_template(&mut task, &template);
        }
    }

    write_task_file(&task)?;
    println!("Created task {}: {}", task_id, title);
    println!("{}", task_path.display());
    Ok(ExitCode::SUCCESS)
}

fn run_start(args: &[String]) -> Result<ExitCode> {
    if args.len() != 1 {
        return Err(UsageError::RequiresOneTaskId {
            command: "task start",
        }
        .into());
    }

    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let workspace_name = current_workspace_name();
    let task_id = &args[0];
    let task_path = find_task_path_by_id(&tasks_dir, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    task.jj.workspace = workspace_name.clone();
    task.jj.change_id = current_jj_change_id()?;
    write_task_file(&task)?;
    write_workspace_task_id(&workspace_state_path(&repo_root, &workspace_name), task_id)?;

    println!("Started task {} in workspace {}", task.id, workspace_name);
    println!();
    println!("{}", render_execution_brief(&task));
    Ok(ExitCode::SUCCESS)
}

fn run_status(args: &[String]) -> Result<ExitCode> {
    if !args.is_empty() {
        return Err(UsageError::UnexpectedArguments {
            command: "task status",
        }
        .into());
    }

    let repo_root = find_repo_root()?;
    let workspace_name = current_workspace_name();
    let active_task = read_workspace_task_id(&workspace_state_path(&repo_root, &workspace_name));
    if active_task.is_empty() {
        println!("No active tjj task for workspace: {workspace_name}");
        return Ok(ExitCode::SUCCESS);
    }

    let task_path = resolve_task_path(&repo_root, &active_task).map_err(|error| match error {
        TjjError::TaskState(TaskStateError::NotFound { .. }) => {
            TaskStateError::WorkspaceTaskFileMissing { task_id: active_task.clone() }.into()
        }
        other => other,
    })?;
    let task = parse_task_file(&task_path)?;
    println!("Workspace: {workspace_name}");
    println!("Active task: {active_task}");
    println!();
    println!("{}", render_task_status(&task));
    Ok(ExitCode::SUCCESS)
}

fn run_show(args: &[String]) -> Result<ExitCode> {
    if args.len() != 1 {
        return Err(UsageError::RequiresOneTaskId {
            command: "task show",
        }
        .into());
    }
    let repo_root = find_repo_root()?;
    let task_path = resolve_task_path(&repo_root, &args[0])?;
    let task = parse_task_file(&task_path)?;
    println!("{}", render_task_show(&task));
    Ok(ExitCode::SUCCESS)
}

fn run_close(args: &[String]) -> Result<ExitCode> {
    let parsed = TaskCloseArgs::parse(args)?;
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let task_path = resolve_task_path(&repo_root, parsed.task_id.as_deref().unwrap_or_default())?;
    let mut task = parse_task_file(&task_path)?;
    let result = close_task(&repo_root, &config, &mut task, parsed.note)?;
    write_task_file(&task)?;
    println!("{}", render_close_result(&result));
    Ok(if result.closed {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn run_cancel(args: &[String]) -> Result<ExitCode> {
    let parsed = TaskCancelArgs::parse(args)?;
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let task_id = parsed.task_id.unwrap_or_default();
    let task_path = resolve_task_path(&repo_root, &task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let cleared_workspaces = clear_task_runtime_bindings(&repo_root, &task.id)?;

    let has_history = task_has_execution_history(&task);
    let deleted = parsed.no_archive || !has_history;
    let archive_path = if deleted {
        delete_task_file(&task_path)?;
        None
    } else {
        Some(archive_task_file(&tasks_dir, &mut task)?)
    };

    let result = crate::model::CancelResult {
        task_id: task.id.clone(),
        deleted,
        archived: archive_path.is_some(),
        task_path,
        archive_path,
        cleared_workspaces,
    };
    println!("{}", render_cancel_result(&result));
    Ok(ExitCode::SUCCESS)
}

fn run_audit(args: &[String]) -> Result<ExitCode> {
    let parsed = TaskAuditArgs::parse(args)?;
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let task_path = resolve_task_path(&repo_root, &parsed.task_id)?;
    let task = parse_task_file(&task_path)?;
    let acceptance = task
        .acceptance
        .iter()
        .find(|item| item.id == parsed.acceptance_id)
        .ok_or_else(|| TaskStateError::AcceptanceNotFound {
            acceptance_id: parsed.acceptance_id.clone(),
        })?;
    if acceptance.item_type != "audited" {
        return Err(TaskStateError::AcceptanceNotAudited {
            acceptance_id: parsed.acceptance_id.clone(),
        }
        .into());
    }

    let result = create_audit_artifact(
        &repo_root,
        &config,
        &task,
        acceptance,
        &parsed.verdict,
        &parsed.summary,
        parsed.auditor_profile.as_deref(),
    )?;
    println!("{}", render_audit_result(&result));
    Ok(ExitCode::SUCCESS)
}

pub fn run(args: &[String]) -> Result<ExitCode> {
    let Some((subcommand, rest)) = args.split_first() else {
        print_usage();
        return Ok(ExitCode::from(2));
    };

    match subcommand.as_str() {
        "create" => run_create(rest),
        "start" => run_start(rest),
        "status" => run_status(rest),
        "show" => run_show(rest),
        "audit" => run_audit(rest),
        "cancel" => run_cancel(rest),
        "close" => run_close(rest),
        _ => {
            print_usage();
            Ok(ExitCode::from(2))
        }
    }
}
