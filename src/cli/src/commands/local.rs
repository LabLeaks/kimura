use std::process::ExitCode;

use clap::Args;

use crate::config::find_repo_root;
use crate::error::Result;
use crate::local::{
    execute_do, execute_done, execute_try,
};
use crate::render::{
    render_do_checkpoint, render_lease_status, render_local_retrieval_packet, render_local_status,
    render_try_archive_result,
};

#[derive(Debug, Args)]
pub struct DoArgs {
    #[arg(long = "this", conflicts_with = "archived_try_id")]
    pub use_current_try: bool,

    #[arg(long = "try", conflicts_with = "use_current_try")]
    pub archived_try_id: Option<String>,

    #[arg(
        value_name = "description",
        num_args = 1..,
        required_unless_present_any = ["use_current_try", "archived_try_id"],
        conflicts_with_all = ["use_current_try", "archived_try_id"]
    )]
    pub description_parts: Vec<String>,
}

#[derive(Debug, Args)]
pub struct TryArgs {
    #[arg(value_name = "description", num_args = 1..)]
    pub description_parts: Vec<String>,
}

pub fn run_do(parsed: DoArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = crate::workspace::current_workspace_name();
    let description = (!parsed.description_parts.is_empty()).then(|| parsed.description_parts.join(" "));
    let result = execute_do(
        &repo_root,
        &workspace_name,
        parsed.use_current_try,
        parsed.archived_try_id.as_deref(),
        description.as_deref(),
    )?;

    if let Some(archived_try) = &result.archived_try {
        println!("{}", render_try_archive_result(archived_try));
        println!();
    }
    println!("{}", result.message);
    println!();
    println!("{}", render_local_retrieval_packet(&result.retrieval_packet));
    println!();
    println!("{}", render_local_status(&result.local_status));
    Ok(ExitCode::SUCCESS)
}

pub fn run_try(args: TryArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = crate::workspace::current_workspace_name();
    let description = args.description_parts.join(" ");

    let result = execute_try(&repo_root, &workspace_name, &description)?;
    if let Some(archived_try) = &result.archived_try {
        println!("{}", render_try_archive_result(archived_try));
        println!();
    }
    println!("{}", result.message);
    println!();
    println!("{}", render_local_status(&result.local_status));
    Ok(ExitCode::SUCCESS)
}

pub fn run_done() -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = crate::workspace::current_workspace_name();
    let result = execute_done(&repo_root, &workspace_name)?;
    println!("Closed active do");
    println!();
    println!("{}", render_do_checkpoint(&result.checkpoint));
    println!();
    println!("{}", render_local_status(&result.local_status));
    println!();
    println!("{}", render_lease_status(&result.lease_status));
    Ok(ExitCode::SUCCESS)
}
