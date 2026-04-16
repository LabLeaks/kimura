/**
@module KIMURA.EDGE.COMMANDS.RUNTIME
Runtime command edge handlers that translate CLI runtime actions into central task-environment runtime setup calls.
*/
// @fileimplements KIMURA.EDGE.COMMANDS.RUNTIME
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::error::Result;
use crate::render::render_linux_bwrap_helper_install_result;
use crate::task_environment_runtime::{
    install_linux_bwrap_helper, InstallLinuxBubblewrapHelperOptions,
};

#[derive(Debug, Subcommand)]
pub enum RuntimeCommand {
    InstallLinuxBwrapHelper(InstallLinuxBwrapHelperArgs),
}

#[derive(Debug, Args)]
pub struct InstallLinuxBwrapHelperArgs {
    #[arg(long)]
    pub source: Option<PathBuf>,

    #[arg(long)]
    pub target: Option<PathBuf>,

    #[arg(long)]
    pub force: bool,
}

pub fn run(command: RuntimeCommand) -> Result<ExitCode> {
    match command {
        RuntimeCommand::InstallLinuxBwrapHelper(args) => {
            let result = install_linux_bwrap_helper(InstallLinuxBubblewrapHelperOptions {
                source_path: args.source,
                target_path: args.target,
                force: args.force,
            })?;
            println!("{}", render_linux_bwrap_helper_install_result(&result));
            Ok(ExitCode::SUCCESS)
        }
    }
}
