use std::process::ExitCode;

use clap::{Args, Subcommand, ValueEnum};

use crate::config::{find_repo_root, load_repo_config};
use crate::error::Result;
use crate::model::ReviewVerdict;
use crate::render::{
    render_accept_result, render_active_task_status, render_cancel_result, render_check_result,
    render_no_active_task_status, render_review_packet, render_signoff_result,
    render_task_create_result, render_task_show, render_task_start_result,
};
use crate::task::{
    accept_existing_task, active_task, cancel_task, check_existing_task, create_task,
    load_descendant_tasks, load_rolled_up_descendant_tasks, load_task, review_task, signoff_task,
    start_task, CreateTaskRequest,
};

#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    Create(TaskCreateArgs),
    Start(TaskStartArgs),
    Status,
    Show(TaskShowArgs),
    Check(TaskCheckArgs),
    Review(TaskReviewArgs),
    Signoff(TaskSignoffArgs),
    Cancel(TaskCancelArgs),
    Accept(TaskAcceptArgs),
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
}

#[derive(Debug, Args)]
pub struct TaskCheckArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,
}

#[derive(Debug, Args)]
pub struct TaskReviewArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,

    #[arg(value_name = "review-id")]
    pub review_id: String,
}

#[derive(Debug, Args)]
pub struct TaskSignoffArgs {
    #[arg(value_name = "task-id")]
    pub task_id: String,

    #[arg(value_name = "review-id")]
    pub review_id: String,

    #[arg(long = "summary")]
    pub summary: String,

    #[arg(long = "verdict", value_enum, default_value_t = ReviewVerdictArg::Pass)]
    pub verdict: ReviewVerdictArg,

    #[arg(long = "reviewer-profile")]
    pub reviewer_profile: Option<String>,
}

fn run_create(args: TaskCreateArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let workspace_name = crate::workspace::current_workspace_name();
    let active_task_id = active_task(&repo_root, &workspace_name)?
        .map(|task| task.id)
        .unwrap_or_default();
    let title = args.title();

    let parent_task = if args.no_parent {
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
    let task = start_task(&repo_root, &config, &workspace_name, &args.task_id)?;

    println!("{}", render_task_start_result(&task));
    Ok(ExitCode::SUCCESS)
}

fn run_status() -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = crate::workspace::current_workspace_name();
    let Some(task) = active_task(&repo_root, &workspace_name)? else {
        println!("{}", render_no_active_task_status(&workspace_name));
        return Ok(ExitCode::SUCCESS);
    };
    let live_descendants = load_descendant_tasks(&repo_root, &task.id)?;
    let rolled_up_descendants = load_rolled_up_descendant_tasks(&repo_root, &task.id)?;

    println!(
        "{}",
        render_active_task_status(
            &workspace_name,
            &task,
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
    let result = check_existing_task(&repo_root, &args.task_id)?;
    println!("{}", render_check_result(&result));
    Ok(if result.failed_checks.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn run_review(args: TaskReviewArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let packet = review_task(&repo_root, &args.task_id, &args.review_id)?;
    println!("{}", render_review_packet(&packet));
    Ok(ExitCode::SUCCESS)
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
    let result = cancel_task(&repo_root, &config, &args.task_id, args.no_archive)?;
    println!("{}", render_cancel_result(&result));
    Ok(ExitCode::SUCCESS)
}

fn run_signoff(args: TaskSignoffArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;
    let result = signoff_task(
        &repo_root,
        &config,
        &args.task_id,
        &args.review_id,
        args.verdict.into(),
        &args.summary,
        args.reviewer_profile.as_deref(),
    )?;
    println!("{}", render_signoff_result(&result));
    Ok(ExitCode::SUCCESS)
}

pub fn run(command: TaskCommand) -> Result<ExitCode> {
    match command {
        TaskCommand::Create(args) => run_create(args),
        TaskCommand::Start(args) => run_start(args),
        TaskCommand::Status => run_status(),
        TaskCommand::Show(args) => run_show(args),
        TaskCommand::Check(args) => run_check(args),
        TaskCommand::Review(args) => run_review(args),
        TaskCommand::Signoff(args) => run_signoff(args),
        TaskCommand::Cancel(args) => run_cancel(args),
        TaskCommand::Accept(args) => run_accept(args),
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ReviewVerdictArg {
    Pass,
    Fail,
}

impl From<ReviewVerdictArg> for ReviewVerdict {
    fn from(value: ReviewVerdictArg) -> Self {
        match value {
            ReviewVerdictArg::Pass => ReviewVerdict::Pass,
            ReviewVerdictArg::Fail => ReviewVerdict::Fail,
        }
    }
}
