/**
@module KIMURA.EDGE
Keeps parsing and user-facing dispatch thin so workflow policy stays out of clap handlers and other edge plumbing.
*/
// @implements KIMURA.EDGE
/**
@module KIMURA.EDGE.CLI
Owns the concrete CLI surface and routes user intent into edge command handlers without embedding workflow rules.
*/
// @implements KIMURA.EDGE.CLI
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::commands::{init, local, rollup, shell, task, template, watch};
use crate::error::Result;
use crate::render::render_error;

#[derive(Debug, Parser)]
#[command(
    name = "kimura",
    bin_name = "kimura",
    about = "Task-first workflow engine on top of jj",
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Init(init::InitArgs),
    Shell {
        #[command(subcommand)]
        command: shell::ShellCommand,
    },
    Do(local::DoArgs),
    Try(local::TryArgs),
    Done,
    Undo,
    Redo,
    Status,
    Rollup(rollup::RollupArgs),
    Task {
        #[command(subcommand)]
        command: task::TaskCommand,
    },
    Template {
        #[command(subcommand)]
        command: template::TemplateCommand,
    },
    Watch {
        #[command(subcommand)]
        command: watch::WatchCommand,
    },
}

fn execute(result: Result<ExitCode>) -> ExitCode {
    match result {
        Ok(code) => code,
        Err(err) => {
            eprintln!("{}", render_error(&err));
            ExitCode::from(1)
        }
    }
}

pub fn run_from_env() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            let code = err.exit_code();
            let _ = err.print();
            return ExitCode::from(code.clamp(0, u8::MAX.into()) as u8);
        }
    };

    match cli.command {
        Command::Init(args) => execute(init::run(args)),
        Command::Shell { command } => execute(shell::run(command)),
        Command::Do(args) => execute(local::run_do(args)),
        Command::Try(args) => execute(local::run_try(args)),
        Command::Done => execute(local::run_done()),
        Command::Undo => execute(local::run_undo()),
        Command::Redo => execute(local::run_redo()),
        Command::Status => execute(task::run_status()),
        Command::Rollup(args) => execute(rollup::run(args)),
        Command::Task { command } => execute(task::run(command)),
        Command::Template { command } => execute(template::run(command)),
        Command::Watch { command } => execute(watch::run(command)),
    }
}
