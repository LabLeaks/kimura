/**
@module KIMURA.EDGE.COMMANDS.ROLLUP
Rollup command edge handler that translates CLI rollup inputs into domain rollup calls and renders the resulting task-state changes.
*/
// @fileimplements KIMURA.EDGE.COMMANDS.ROLLUP
use std::process::ExitCode;

use clap::Args;

use crate::config::find_repo_root;
use crate::error::Result;
use crate::render::render_rollup_result;
use crate::rollup::execute_rollup;

#[derive(Debug, Args)]
pub struct RollupArgs {
    #[arg(long = "onto")]
    pub onto: Option<String>,

    #[arg(value_name = "task-id", num_args = 1..)]
    pub task_ids: Vec<String>,
}

pub fn run(args: RollupArgs) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let result = execute_rollup(&repo_root, &args.task_ids, args.onto.as_deref())?;
    println!("{}", render_rollup_result(&result));
    Ok(ExitCode::SUCCESS)
}
