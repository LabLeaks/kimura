/**
@module KIMURA.EDGE.COMMANDS.TASK
Task command edge handlers that translate CLI task actions into runtime and domain calls.
*/
// @fileimplements KIMURA.EDGE.COMMANDS.TASK
use std::process::{Command, ExitCode};

use clap::{Args, Subcommand};

use crate::acceptance::{
    accept_existing_task, check_existing_task,
    check_existing_task_without_privileged_review_attestation,
};
use crate::codex_app_server::run_supervised_session;
use crate::config::{find_repo_root, load_repo_config};
use crate::error::Result;
use crate::render::{
    render_accept_result, render_active_task_status, render_cancel_result, render_check_result,
    render_no_active_task_status, render_paused_task_status, render_task_create_result,
    render_task_fork_result, render_task_launch_result, render_task_pause_result,
    render_task_resume_result, render_task_show, render_task_start_result,
};
use crate::task_contract::{create_task, CreateTaskRequest};
use crate::task_launch::{task_review, task_work};
use crate::task_launch_types::{
    SpawnedLaunchCommand, SupervisedCodexSession, TaskLaunchAction, TaskLaunchResult,
};
use crate::task_lifecycle::{cancel_task, fork_task};
use crate::task_view::{load_active_task_status_view, load_task_show_view, ActiveTaskStatusView};
use crate::workspace_discovery::current_workspace_name;
use crate::workspace_lifecycle::{active_task, pause_task, resume_task, start_task};

const LAUNCH_SURFACE_ENV: &str = "KIMURA_LAUNCH_SURFACE";

#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    Create(TaskCreateArgs),
    Fork(TaskForkArgs),
    Start(TaskStartArgs),
    Work(TaskWorkArgs),
    Pause(TaskPauseArgs),
    Resume(TaskResumeArgs),
    Review(TaskReviewArgs),
    Status,
    Show(TaskShowArgs),
    Check(TaskCheckArgs),
    Cancel(TaskCancelArgs),
    Accept(TaskAcceptArgs),
}

#[derive(Debug, Args)]
pub struct TaskCreateArgs {
    #[arg(long = "title", hide = true, conflicts_with = "title_parts")]
    pub explicit_title: Option<String>,

    #[arg(long = "parent", conflicts_with = "root")]
    pub parent_task: Option<String>,

    #[arg(long = "root")]
    pub root: bool,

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
pub struct TaskForkArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

#[derive(Debug, Args)]
pub struct TaskStartArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

#[derive(Debug, Args)]
pub struct TaskWorkArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

#[derive(Debug, Args)]
pub struct TaskPauseArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,

    #[arg(long = "force")]
    pub force: bool,
}

#[derive(Debug, Args)]
pub struct TaskResumeArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

#[derive(Debug, Args)]
pub struct TaskReviewArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

#[derive(Debug, Args)]
pub struct TaskShowArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

#[derive(Debug, Args)]
pub struct TaskAcceptArgs {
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

    #[arg(long = "force")]
    pub force: bool,
}

#[derive(Debug, Args)]
pub struct TaskCheckArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

fn run_create(args: TaskCreateArgs) -> Result<ExitCode> {
    ensure_ordinary_work_surface_allows_task_create(&args)?;
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let workspace_name = current_workspace_name()?;
    let active_task_id = active_task(&repo_root, &workspace_name)?
        .map(|task| task.id)
        .unwrap_or_default();
    let title = args.title();

    let parent_task = if args.root {
        String::new()
    } else if let Some(parent) = args.parent_task {
        parent
    } else if active_task_id.is_empty() {
        String::new()
    } else {
        active_task_id
    };

    let task = create_task(
        &repo_root,
        &config,
        &CreateTaskRequest {
            title: title.clone(),
            parent_task,
            template_ref: args.template,
        },
    )?;
    println!("{}", render_task_create_result(&task, &title));
    Ok(ExitCode::SUCCESS)
}

fn run_start(args: TaskStartArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let workspace_name = current_workspace_name()?;
    let result = start_task(&repo_root, &config, &workspace_name, &args.task_id)?;
    println!("{}", render_task_start_result(&result));
    Ok(ExitCode::SUCCESS)
}

fn run_fork(args: TaskForkArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let result = fork_task(&repo_root, &config, &args.task_id)?;
    println!("{}", render_task_fork_result(&result));
    Ok(ExitCode::SUCCESS)
}

fn run_work(args: TaskWorkArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let result = task_work(&repo_root, &args.task_id)?;
    execute_launch(result)
}

fn run_pause(args: TaskPauseArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let result = pause_task(&repo_root, &args.task_id, args.force)?;
    println!("{}", render_task_pause_result(&result));
    Ok(ExitCode::SUCCESS)
}

fn run_resume(args: TaskResumeArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let result = resume_task(&repo_root, &args.task_id)?;
    println!("{}", render_task_resume_result(&result));
    Ok(ExitCode::SUCCESS)
}

fn run_review(args: TaskReviewArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let result = task_review(&repo_root, &args.task_id)?;
    execute_launch(result)
}

fn launched_from_ordinary_work_surface() -> bool {
    std::env::var(LAUNCH_SURFACE_ENV).ok().as_deref() == Some("work")
}

fn ensure_ordinary_work_surface_allows_task_create(args: &TaskCreateArgs) -> Result<()> {
    if launched_from_ordinary_work_surface() && (args.root || args.parent_task.is_some()) {
        return Err(
            crate::error::TaskStateError::WorkSessionTaskCreateMustStayInCurrentTaskScope.into(),
        );
    }
    Ok(())
}

fn ensure_ordinary_work_surface_allows_task_accept(task_id: &str) -> Result<()> {
    if launched_from_ordinary_work_surface() {
        return Err(crate::error::TaskStateError::WorkSessionTaskAcceptBlocked {
            task_id: task_id.to_string(),
        }
        .into());
    }
    Ok(())
}

fn execute_launch(result: TaskLaunchResult) -> Result<ExitCode> {
    eprintln!("{}", render_task_launch_result(&result));
    match result.action {
        TaskLaunchAction::SpawnCommand(command) => run_spawned_launch(command),
        TaskLaunchAction::RunCodexSession(session) => run_supervised_codex_session(*session),
    }
}

fn run_spawned_launch(command: SpawnedLaunchCommand) -> Result<ExitCode> {
    let rendered_command = std::iter::once(command.program.as_str())
        .chain(command.args.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ");

    let mut child = Command::new(&command.program);
    child.current_dir(&command.cwd);
    child.args(&command.args);
    for (key, value) in &command.env {
        child.env(key, value);
    }
    let status = child
        .status()
        .map_err(|source| crate::error::CommandError::Spawn {
            program: rendered_command,
            source,
        })?;

    if status.success() {
        Ok(ExitCode::SUCCESS)
    } else {
        let code = match status.code() {
            Some(value) if (0..=255).contains(&value) => value as u8,
            Some(_) | None => 1,
        };
        Ok(ExitCode::from(code))
    }
}

fn run_supervised_codex_session(session: SupervisedCodexSession) -> Result<ExitCode> {
    let repo_root = session.repo_root.clone();
    let review_secret = session.review_signing_secret_path.clone();
    let post_check_task_id = session.post_check_task_id.clone();
    let post_check_review_handoff_task_id = session.post_check_review_handoff_task_id.clone();

    run_supervised_session(session)?;

    if let (Some(repo_root), Some(task_id)) = (repo_root, post_check_task_id) {
        let config = load_repo_config(&repo_root)?;
        let previous_secret = std::env::var_os("KIMURA_REVIEW_SIGNING_SECRET_PATH");
        if let Some(secret) = &review_secret {
            std::env::set_var("KIMURA_REVIEW_SIGNING_SECRET_PATH", secret);
        }
        let result = if post_check_review_handoff_task_id.is_some() {
            check_existing_task_without_privileged_review_attestation(&repo_root, &config, &task_id)
        } else {
            check_existing_task(&repo_root, &config, &task_id)
        };
        match previous_secret {
            Some(value) => std::env::set_var("KIMURA_REVIEW_SIGNING_SECRET_PATH", value),
            None => std::env::remove_var("KIMURA_REVIEW_SIGNING_SECRET_PATH"),
        }
        let result = result?;
        println!("{}", render_check_result(&result));
        if result.ready_to_accept {
            if let Some(task_id) = post_check_review_handoff_task_id {
                println!("Next: run `kimura task review {task_id}`");
            }
        }
    }

    Ok(ExitCode::SUCCESS)
}

pub fn run_status() -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = current_workspace_name()?;
    match load_active_task_status_view(&repo_root, &workspace_name)? {
        ActiveTaskStatusView::None => {
            println!("{}", render_no_active_task_status(&workspace_name));
        }
        ActiveTaskStatusView::Paused(view) => {
            println!("{}", render_paused_task_status(&workspace_name, &view));
        }
        ActiveTaskStatusView::Active(view) => {
            println!("{}", render_active_task_status(&workspace_name, &view));
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn run_show(args: TaskShowArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let view = load_task_show_view(&repo_root, &args.task_id)?;
    println!("{}", render_task_show(&view));
    Ok(ExitCode::SUCCESS)
}

fn run_check(args: TaskCheckArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let result = check_existing_task(&repo_root, &config, &args.task_id)?;
    println!("{}", render_check_result(&result));
    Ok(if result.ready_to_accept {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn run_accept(args: TaskAcceptArgs) -> Result<ExitCode> {
    ensure_ordinary_work_surface_allows_task_accept(&args.task_id)?;
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let result = accept_existing_task(
        &repo_root,
        &config,
        &args.task_id,
        args.note.unwrap_or_default(),
    )?;
    println!("{}", render_accept_result(&result));
    Ok(if result.accepted {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn run_cancel(args: TaskCancelArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let result = cancel_task(
        &repo_root,
        &config,
        &args.task_id,
        args.no_archive,
        args.force,
    )?;
    println!("{}", render_cancel_result(&result));
    Ok(ExitCode::SUCCESS)
}

pub fn run(command: TaskCommand) -> Result<ExitCode> {
    match command {
        TaskCommand::Create(args) => run_create(args),
        TaskCommand::Fork(args) => run_fork(args),
        TaskCommand::Start(args) => run_start(args),
        TaskCommand::Work(args) => run_work(args),
        TaskCommand::Pause(args) => run_pause(args),
        TaskCommand::Resume(args) => run_resume(args),
        TaskCommand::Review(args) => run_review(args),
        TaskCommand::Status => run_status(),
        TaskCommand::Show(args) => run_show(args),
        TaskCommand::Check(args) => run_check(args),
        TaskCommand::Cancel(args) => run_cancel(args),
        TaskCommand::Accept(args) => run_accept(args),
    }
}
