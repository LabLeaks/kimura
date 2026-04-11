use std::process::ExitCode;

mod acceptance;
mod audit;
mod cli;
mod commands;
mod config;
mod error;
mod init;
mod lease;
mod local;
mod model;
mod render;
mod rollup;
mod shell;
mod task;
mod template;
mod vcs;
mod watch;
mod wire;
mod workspace;

fn main() -> ExitCode {
    cli::run_from_env()
}
