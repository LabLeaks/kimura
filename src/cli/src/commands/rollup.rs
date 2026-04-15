/**
@module KIMURA.EDGE.COMMANDS.ROLLUP
Rollup command edge handler that translates CLI rollup inputs into domain rollup calls and shell handoff behavior.
*/
// @fileimplements KIMURA.EDGE.COMMANDS.ROLLUP
use std::process::ExitCode;

use clap::Args;

use crate::config::find_repo_root;
use crate::error::Result;
use crate::render::render_rollup_result;
use crate::rollup::execute_rollup;
use crate::shell::{render_task_shell_enter, render_task_shell_exit, shell_handoff_enabled};
use crate::workspace_lifecycle::task_shell_handoff_target;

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
    let rendered = render_rollup_result(&result);
    if shell_handoff_enabled() {
        eprintln!("{rendered}");
        if let Some(parent_id) = &result.target_task_id {
            let handoff = task_shell_handoff_target(&repo_root, parent_id)?;
            println!(
                "{}",
                render_task_shell_enter(
                    &handoff.workspace_root,
                    &handoff.task.jj.workspace,
                    &handoff.session_credential_path,
                )
            );
        } else {
            println!("{}", render_task_shell_exit(&repo_root, true, true));
        }
    } else {
        println!("{rendered}");
    }
    Ok(ExitCode::SUCCESS)
}
