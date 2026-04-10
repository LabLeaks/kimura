use std::process::ExitCode;

use crate::config::{find_repo_root, load_repo_config};
use crate::error::{Result, UsageError};
use crate::render::{
    render_watch_scope_list, render_watch_start_result, render_watch_status, render_watch_stop_result,
};
use crate::usage::print_usage;
use crate::watch::{
    add_watch_scopes, parse_watch_run_args, remove_watch_scopes, run_watch_loop, start_watch, stop_watch,
    watch_status,
};

pub fn run(args: &[String]) -> Result<ExitCode> {
    let repo_root = find_repo_root()?;
    let config = load_repo_config(&repo_root)?;

    let Some((subcommand, rest)) = args.split_first() else {
        print_usage();
        return Ok(ExitCode::from(2));
    };

    match subcommand.as_str() {
        "start" => {
            let result = start_watch(&repo_root, &config, rest)?;
            println!("{}", render_watch_start_result(&result));
            Ok(ExitCode::SUCCESS)
        }
        "add" => {
            let scopes = add_watch_scopes(&repo_root, rest)?;
            println!("{}", render_watch_scope_list(&scopes));
            Ok(ExitCode::SUCCESS)
        }
        "remove" => {
            let scopes = remove_watch_scopes(&repo_root, rest)?;
            println!("{}", render_watch_scope_list(&scopes));
            Ok(ExitCode::SUCCESS)
        }
        "list" => {
            if !rest.is_empty() {
                return Err(UsageError::UnexpectedArguments {
                    command: "watch list",
                }
                .into());
            }
            println!("{}", render_watch_scope_list(&config.protected_paths));
            Ok(ExitCode::SUCCESS)
        }
        "status" => {
            if !rest.is_empty() {
                return Err(UsageError::UnexpectedArguments {
                    command: "watch status",
                }
                .into());
            }
            let result = watch_status(&repo_root)?;
            println!("{}", render_watch_status(&result));
            Ok(if result.running {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        "stop" => {
            if !rest.is_empty() {
                return Err(UsageError::UnexpectedArguments {
                    command: "watch stop",
                }
                .into());
            }
            let result = stop_watch(&repo_root)?;
            println!("{}", render_watch_stop_result(&result));
            Ok(if result.stopped {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        "run" => {
            let options = parse_watch_run_args(rest, config.default_watch_poll_ms)?;
            run_watch_loop(&repo_root, &config, &options)?;
            Ok(ExitCode::SUCCESS)
        }
        _ => {
            print_usage();
            Ok(ExitCode::from(2))
        }
    }
}
