use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Subcommand, ValueEnum};

use crate::acceptance::close_task;
use crate::audit::create_audit_artifact;
use crate::config::{find_repo_root, load_repo_config};
use crate::error::{Result, TaskStateError, TjjError};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AuditVerdict {
    Pass,
    Fail,
}

impl AuditVerdict {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    Create(TaskCreateArgs),
    Start(TaskStartArgs),
    Status,
    Show(TaskShowArgs),
    Audit(TaskAuditArgs),
    Cancel(TaskCancelArgs),
    Close(TaskCloseArgs),
}

#[derive(Debug, Args)]
pub struct TaskCreateArgs {
    #[arg(long = "title", hide = true, conflicts_with = "title_parts")]
    pub explicit_title: Option<String>,

    #[arg(long = "parent", conflicts_with = "no_parent")]
    pub parent_task: Option<String>,

    #[arg(long = "no-parent")]
    pub no_parent: bool,

    #[arg(long = "template")]
    pub template: Option<String>,

    #[arg(
        value_name = "title",
        num_args = 1..,
        required_unless_present = "explicit_title",
        conflicts_with = "explicit_title"
    )]
    pub title_parts: Vec<String>,
}

impl TaskCreateArgs {
    fn title(&self) -> String {
        self.explicit_title
            .clone()
            .unwrap_or_else(|| self.title_parts.join(" "))
            .trim()
            .to_string()
    }
}

#[derive(Debug, Args)]
pub struct TaskStartArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

#[derive(Debug, Args)]
pub struct TaskShowArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

#[derive(Debug, Args)]
pub struct TaskCloseArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,

    #[arg(long = "note")]
    pub note: Option<String>,
}

#[derive(Debug, Args)]
pub struct TaskCancelArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,

    #[arg(long = "no-archive")]
    pub no_archive: bool,
}

#[derive(Debug, Args)]
pub struct TaskAuditArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,

    #[arg(value_name = "acceptance-id")]
    pub acceptance_id: String,

    #[arg(long = "summary")]
    pub summary: String,

    #[arg(long = "verdict", value_enum, default_value_t = AuditVerdict::Pass)]
    pub verdict: AuditVerdict,

    #[arg(long = "auditor-profile")]
    pub auditor_profile: Option<String>,
}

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

fn run_create(args: TaskCreateArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    fs::create_dir_all(&tasks_dir).map_err(|source| TjjError::Io {
        context: format!("creating {}", tasks_dir.display()),
        source,
    })?;

    let workspace_name = current_workspace_name();
    let active_task = read_workspace_task_id(&workspace_state_path(&repo_root, &workspace_name));
    let title = args.title();

    let parent_task = if args.no_parent {
        String::new()
    } else if let Some(parent) = args.parent_task {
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
    if let Some(template_ref) = args.template {
        let path = resolve_template_ref(&repo_root, &config, &template_ref);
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

fn run_start(args: TaskStartArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let workspace_name = current_workspace_name();
    let task_path = find_task_path_by_id(&tasks_dir, &args.task_id)?;
    let mut task = parse_task_file(&task_path)?;
    task.jj.workspace = workspace_name.clone();
    task.jj.change_id = current_jj_change_id()?;
    write_task_file(&task)?;
    write_workspace_task_id(&workspace_state_path(&repo_root, &workspace_name), &args.task_id)?;

    println!("Started task {} in workspace {}", task.id, workspace_name);
    println!();
    println!("{}", render_execution_brief(&task));
    Ok(ExitCode::SUCCESS)
}

fn run_status() -> Result<ExitCode> {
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

fn run_show(args: TaskShowArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let task_path = resolve_task_path(&repo_root, &args.task_id)?;
    let task = parse_task_file(&task_path)?;
    println!("{}", render_task_show(&task));
    Ok(ExitCode::SUCCESS)
}

fn run_close(args: TaskCloseArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let task_path = resolve_task_path(&repo_root, &args.task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let result = close_task(
        &repo_root,
        &config,
        &mut task,
        args.note.unwrap_or_default(),
    )?;
    write_task_file(&task)?;
    println!("{}", render_close_result(&result));
    Ok(if result.closed {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn run_cancel(args: TaskCancelArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let task_path = resolve_task_path(&repo_root, &args.task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let cleared_workspaces = clear_task_runtime_bindings(&repo_root, &task.id)?;

    let has_history = task_has_execution_history(&task);
    let deleted = args.no_archive || !has_history;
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

fn run_audit(args: TaskAuditArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let task_path = resolve_task_path(&repo_root, &args.task_id)?;
    let task = parse_task_file(&task_path)?;
    let acceptance = task
        .acceptance
        .iter()
        .find(|item| item.id == args.acceptance_id)
        .ok_or_else(|| TaskStateError::AcceptanceNotFound {
            acceptance_id: args.acceptance_id.clone(),
        })?;
    if acceptance.item_type != "audited" {
        return Err(TaskStateError::AcceptanceNotAudited {
            acceptance_id: args.acceptance_id.clone(),
        }
        .into());
    }

    let result = create_audit_artifact(
        &repo_root,
        &config,
        &task,
        acceptance,
        args.verdict.as_str(),
        &args.summary,
        args.auditor_profile.as_deref(),
    )?;
    println!("{}", render_audit_result(&result));
    Ok(ExitCode::SUCCESS)
}

pub fn run(command: TaskCommand) -> Result<ExitCode> {
    match command {
        TaskCommand::Create(args) => run_create(args),
        TaskCommand::Start(args) => run_start(args),
        TaskCommand::Status => run_status(),
        TaskCommand::Show(args) => run_show(args),
        TaskCommand::Audit(args) => run_audit(args),
        TaskCommand::Cancel(args) => run_cancel(args),
        TaskCommand::Close(args) => run_close(args),
    }
}
