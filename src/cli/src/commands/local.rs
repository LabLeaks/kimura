/**
@module KIMURA.EDGE.COMMANDS.LOCAL_EXECUTION
Local-execution command edge handlers for `do`, `try`, `done`, `undo`, and `redo`.
*/
// @fileimplements KIMURA.EDGE.COMMANDS.LOCAL_EXECUTION
use std::process::ExitCode;

use clap::Args;

use crate::config::find_repo_root;
use crate::error::Result;
use crate::local_activation::{execute_do, execute_try};
use crate::local_closeout::{execute_done, execute_redo, execute_undo};
use crate::render::{
    render_do_command_result, render_done_command_result, render_try_command_result,
    render_undo_command_result,
};
use crate::workspace_discovery::current_workspace_name;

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
    let workspace_name = current_workspace_name()?;
    let description =
        (!parsed.description_parts.is_empty()).then(|| parsed.description_parts.join(" "));
    let result = execute_do(
        &repo_root,
        &workspace_name,
        parsed.use_current_try,
        parsed.archived_try_id.as_deref(),
        description.as_deref(),
    )?;

    println!("{}", render_do_command_result(&result));
    Ok(ExitCode::SUCCESS)
}

pub fn run_try(args: TryArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = current_workspace_name()?;
    let description = args.description_parts.join(" ");

    let result = execute_try(&repo_root, &workspace_name, &description)?;
    println!("{}", render_try_command_result(&result));
    Ok(ExitCode::SUCCESS)
}

pub fn run_done() -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = current_workspace_name()?;
    let result = execute_done(&repo_root, &workspace_name)?;
    println!("{}", render_done_command_result(&result));
    Ok(ExitCode::SUCCESS)
}

pub fn run_undo() -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = current_workspace_name()?;
    let result = execute_undo(&repo_root, &workspace_name)?;
    println!("{}", render_undo_command_result(&result));
    Ok(ExitCode::SUCCESS)
}

pub fn run_redo() -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let workspace_name = current_workspace_name()?;
    let result = execute_redo(&repo_root, &workspace_name)?;
    println!("{}", render_do_command_result(&result));
    Ok(ExitCode::SUCCESS)
}
