/**
@module KIMURA.EDGE.COMMANDS.WATCH
Watcher command edge handlers that start, stop, inspect, and run the watcher loop.
*/
// @fileimplements KIMURA.EDGE.COMMANDS.WATCH
use std::process::ExitCode;

use clap::{value_parser, Args, Subcommand};

use crate::config::{find_repo_root, load_repo_config};
use crate::error::Result;
use crate::render::{render_watch_start_result, render_watch_status, render_watch_stop_result};
use crate::watch::{
    run_repo_watch_loop, run_watch_loop, start_watch, stop_watch, watch_status,
    RepoWatchRunOptions, WatchRunOptions, WatchStartOptions,
};

#[derive(Debug, Subcommand)]
pub enum WatchCommand {
    Start(WatchStartArgs),
    Status(WatchScopeArgs),
    Stop(WatchScopeArgs),
    #[command(hide = true)]
    Run(WatchRunArgs),
    #[command(hide = true)]
    RunRepo(WatchRunRepoArgs),
}

#[derive(Debug, Args)]
pub struct WatchStartArgs {
    #[arg(long = "poll-ms", value_parser = value_parser!(u64).range(1..))]
    pub poll_interval_ms: Option<u64>,

    #[arg(long = "workspace", hide = true)]
    pub workspace_name: Option<String>,
}

#[derive(Debug, Args, Default)]
pub struct WatchScopeArgs {
    #[arg(long = "workspace", hide = true)]
    pub workspace_name: Option<String>,
}

#[derive(Debug, Args)]
pub struct WatchRunArgs {
    #[arg(long = "workspace")]
    pub workspace_name: String,

    #[arg(long = "poll-ms", value_parser = value_parser!(u64).range(1..))]
    pub poll_interval_ms: Option<u64>,
}

#[derive(Debug, Args)]
pub struct WatchRunRepoArgs {
    #[arg(long = "poll-ms", value_parser = value_parser!(u64).range(1..))]
    pub poll_interval_ms: Option<u64>,
}

pub fn run(command: WatchCommand) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;

    match command {
        WatchCommand::Start(args) => {
            let options = WatchStartOptions {
                poll_interval_ms: args
                    .poll_interval_ms
                    .unwrap_or(config.default_watch_poll_ms),
                workspace_override: args.workspace_name,
            };
            let result = start_watch(&repo_root, &config, &options)?;
            println!("{}", render_watch_start_result(&result));
            Ok(ExitCode::SUCCESS)
        }
        WatchCommand::Status(args) => {
            let result = watch_status(&repo_root, args.workspace_name.as_deref())?;
            println!("{}", render_watch_status(&result));
            Ok(if result.running {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        WatchCommand::Stop(args) => {
            let result = stop_watch(&repo_root, args.workspace_name.as_deref())?;
            println!("{}", render_watch_stop_result(&result));
            Ok(if result.stopped {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        WatchCommand::Run(args) => {
            let options = WatchRunOptions {
                workspace_name: args.workspace_name,
                poll_interval_ms: args
                    .poll_interval_ms
                    .unwrap_or(config.default_watch_poll_ms),
            };
            run_watch_loop(&repo_root, &config, &options)?;
            Ok(ExitCode::SUCCESS)
        }
        WatchCommand::RunRepo(args) => {
            let options = RepoWatchRunOptions {
                poll_interval_ms: args
                    .poll_interval_ms
                    .unwrap_or(config.default_watch_poll_ms),
            };
            run_repo_watch_loop(&repo_root, &config, &options)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}
