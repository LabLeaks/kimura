use std::process::ExitCode;

use clap::{value_parser, Args, Subcommand};

use crate::config::{find_repo_root, load_repo_config};
use crate::error::Result;
use crate::render::{
    render_watch_scope_add_result, render_watch_scope_list_result,
    render_watch_scope_remove_result, render_watch_start_result, render_watch_status,
    render_watch_stop_result,
};
use crate::watch::{
    add_watch_scopes, remove_watch_scopes, run_watch_loop, start_watch, stop_watch, watch_status,
    WatchRunOptions, WatchStartOptions,
};

#[derive(Debug, Subcommand)]
pub enum WatchCommand {
    Start(WatchStartArgs),
    Add(WatchMatcherArgs),
    Remove(WatchMatcherArgs),
    List,
    Status,
    Stop,
    #[command(hide = true)]
    Run(WatchRunArgs),
}

#[derive(Debug, Args)]
pub struct WatchStartArgs {
    #[arg(long = "poll-ms", value_parser = value_parser!(u64).range(1..))]
    pub poll_interval_ms: Option<u64>,

    #[arg(long = "add")]
    pub session_additions: Vec<String>,

    #[arg(long = "ignore")]
    pub session_ignores: Vec<String>,
}

#[derive(Debug, Args)]
pub struct WatchMatcherArgs {
    #[arg(value_name = "matcher", num_args = 1..)]
    pub matchers: Vec<String>,
}

#[derive(Debug, Args)]
pub struct WatchRunArgs {
    #[arg(long = "workspace")]
    pub workspace_name: String,

    #[arg(long = "poll-ms", value_parser = value_parser!(u64).range(1..))]
    pub poll_interval_ms: Option<u64>,

    #[arg(long = "add")]
    pub session_additions: Vec<String>,

    #[arg(long = "ignore")]
    pub session_ignores: Vec<String>,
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
                session_additions: args.session_additions,
                session_ignores: args.session_ignores,
            };
            let result = start_watch(&repo_root, &config, &options)?;
            println!("{}", render_watch_start_result(&result));
            Ok(ExitCode::SUCCESS)
        }
        WatchCommand::Add(args) => {
            let scopes = add_watch_scopes(&repo_root, &args.matchers)?;
            println!("{}", render_watch_scope_add_result(&scopes));
            Ok(ExitCode::SUCCESS)
        }
        WatchCommand::Remove(args) => {
            let scopes = remove_watch_scopes(&repo_root, &args.matchers)?;
            println!("{}", render_watch_scope_remove_result(&scopes));
            Ok(ExitCode::SUCCESS)
        }
        WatchCommand::List => {
            println!(
                "{}",
                render_watch_scope_list_result(&config.protected_paths)
            );
            Ok(ExitCode::SUCCESS)
        }
        WatchCommand::Status => {
            let result = watch_status(&repo_root)?;
            println!("{}", render_watch_status(&result));
            Ok(if result.running {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        WatchCommand::Stop => {
            let result = stop_watch(&repo_root)?;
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
                session_additions: args.session_additions,
                session_ignores: args.session_ignores,
            };
            run_watch_loop(&repo_root, &config, &options)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}
