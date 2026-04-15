use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::acceptance::{accept_existing_task, check_existing_task};
use crate::config::{find_repo_root, load_repo_config};
use crate::error::Result;
use crate::local::inspect_local_state;
use crate::render::{
    render_accept_result, render_active_task_status, render_cancel_result, render_check_result,
    render_no_active_task_status, render_paused_task_status, render_task_create_result,
    render_task_fork_result, render_task_pause_result, render_task_resume_result,
    render_task_show, render_task_start_result,
};
use crate::shell::{render_task_shell_enter, render_task_shell_exit, shell_handoff_enabled};
use crate::task_contract::{create_task, CreateTaskRequest};
use crate::task_graph::{load_descendant_tasks, load_rolled_up_descendant_tasks};
use crate::task_lifecycle::{cancel_task, fork_task};
use crate::task_store::load_task;
use crate::workspace_lifecycle::{active_task, pause_task, paused_task, resume_task, start_task};
use crate::workspace::{current_workspace_root, workspace_root_for};

#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    Create(TaskCreateArgs),
    Fork(TaskForkArgs),
    Start(TaskStartArgs),
    Pause(TaskPauseArgs),
    Resume(TaskResumeArgs),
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
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let workspace_name = crate::workspace::current_workspace_name();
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
    let workspace_name = crate::workspace::current_workspace_name();
    let result = start_task(&repo_root, &config, &workspace_name, &args.task_id)?;

    if shell_handoff_enabled() {
        eprintln!("{}", render_task_start_result(&result));
        println!(
            "{}",
            render_task_shell_enter(
                &result.workspace_root,
                &result.task.jj.workspace,
                &result.session_credential_path,
            )
        );
    } else {
        println!("{}", render_task_start_result(&result));
    }
    Ok(ExitCode::SUCCESS)
}

fn run_fork(args: TaskForkArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let result = fork_task(&repo_root, &config, &args.task_id)?;
    println!("{}", render_task_fork_result(&result));
    Ok(ExitCode::SUCCESS)
}

fn run_pause(args: TaskPauseArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let current_root = current_workspace_root();
    let result = pause_task(&repo_root, &args.task_id, args.force)?;
    if shell_handoff_enabled() {
        let leave_workspace = current_root
            .as_ref()
            .is_some_and(|current| current == &result.workspace_root);
        let clear_session_env = leave_workspace
            || std::env::var("KIMURA_WORKSPACE_NAME")
                .ok()
                .as_deref()
                == Some(result.task.jj.workspace.as_str());
        eprintln!("{}", render_task_pause_result(&result));
        println!(
            "{}",
            render_task_shell_exit(&repo_root, leave_workspace, clear_session_env)
        );
    } else {
        println!("{}", render_task_pause_result(&result));
    }
    Ok(ExitCode::SUCCESS)
}

fn run_resume(args: TaskResumeArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let result = resume_task(&repo_root, &args.task_id)?;
    if shell_handoff_enabled() {
        eprintln!("{}", render_task_resume_result(&result));
        println!(
            "{}",
            render_task_shell_enter(
                &result.workspace_root,
                &result.task.jj.workspace,
                &result.session_credential_path,
            )
        );
    } else {
        println!("{}", render_task_resume_result(&result));
    }
    Ok(ExitCode::SUCCESS)
}

pub fn run_status() -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = crate::workspace::current_workspace_name();
    let Some(task) = active_task(&repo_root, &workspace_name)? else {
        if let Some(task) = paused_task(&repo_root, &workspace_name)? {
            let live_descendants = load_descendant_tasks(&repo_root, &task.id)?;
            let rolled_up_descendants = load_rolled_up_descendant_tasks(&repo_root, &task.id)?;
            let local_status = inspect_local_state(&repo_root, &workspace_name)?;
            println!(
                "{}",
                render_paused_task_status(
                    &workspace_name,
                    &task,
                    local_status.state.as_ref(),
                    &live_descendants,
                    &rolled_up_descendants
                )
            );
            return Ok(ExitCode::SUCCESS);
        }
        println!("{}", render_no_active_task_status(&workspace_name));
        return Ok(ExitCode::SUCCESS);
    };
    let live_descendants = load_descendant_tasks(&repo_root, &task.id)?;
    let rolled_up_descendants = load_rolled_up_descendant_tasks(&repo_root, &task.id)?;
    let local_status = inspect_local_state(&repo_root, &workspace_name)?;

    println!(
        "{}",
        render_active_task_status(
            &workspace_name,
            &task,
            local_status.state.as_ref(),
            &live_descendants,
            &rolled_up_descendants
        )
    );
    Ok(ExitCode::SUCCESS)
}

fn run_show(args: TaskShowArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let task = load_task(&repo_root, &args.task_id)?;
    let live_descendants = load_descendant_tasks(&repo_root, &task.id)?;
    let rolled_up_descendants = load_rolled_up_descendant_tasks(&repo_root, &task.id)?;
    println!(
        "{}",
        render_task_show(&task, &live_descendants, &rolled_up_descendants)
    );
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
    let current_root = current_workspace_root();
    let task = load_task(&repo_root, &args.task_id)?;
    let target_workspace_root = if task.jj.workspace.trim().is_empty() {
        repo_root.clone()
    } else {
        workspace_root_for(&repo_root, &task.jj.workspace).unwrap_or_else(|_| repo_root.clone())
    };
    let result = cancel_task(
        &repo_root,
        &config,
        &args.task_id,
        args.no_archive,
        args.force,
    )?;
    if shell_handoff_enabled() {
        let leave_workspace = current_root
            .as_ref()
            .is_some_and(|current| current == &target_workspace_root);
        let clear_session_env = leave_workspace
            || std::env::var("KIMURA_WORKSPACE_NAME").ok().as_deref()
                == Some(task.jj.workspace.as_str());
        eprintln!("{}", render_cancel_result(&result));
        println!(
            "{}",
            render_task_shell_exit(&repo_root, leave_workspace, clear_session_env)
        );
    } else {
        println!("{}", render_cancel_result(&result));
    }
    Ok(ExitCode::SUCCESS)
}

pub fn run(command: TaskCommand) -> Result<ExitCode> {
    match command {
        TaskCommand::Create(args) => run_create(args),
        TaskCommand::Fork(args) => run_fork(args),
        TaskCommand::Start(args) => run_start(args),
        TaskCommand::Pause(args) => run_pause(args),
        TaskCommand::Resume(args) => run_resume(args),
        TaskCommand::Status => run_status(),
        TaskCommand::Show(args) => run_show(args),
        TaskCommand::Check(args) => run_check(args),
        TaskCommand::Cancel(args) => run_cancel(args),
        TaskCommand::Accept(args) => run_accept(args),
    }
}
