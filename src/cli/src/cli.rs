use std::env;
use std::process::ExitCode;

use crate::commands::{init, local, task, template, watch};
use crate::error::Result;
use crate::render::render_error;
use crate::usage::print_usage;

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
    let args: Vec<String> = env::args().collect();

    match args.as_slice() {
        [_bin, command, rest @ ..] if command == "init" => execute(init::run(rest)),
        [_bin, command, rest @ ..] if command == "do" => execute(local::run_do(rest)),
        [_bin, command, rest @ ..] if command == "try" => execute(local::run_try(rest)),
        [_bin, command, rest @ ..] if command == "done" => execute(local::run_done(rest)),
        [_bin, command, rest @ ..] if command == "task" => execute(task::run(rest)),
        [_bin, command, rest @ ..] if command == "template" => execute(template::run(rest)),
        [_bin, command, rest @ ..] if command == "watch" => execute(watch::run(rest)),
        _ => {
            print_usage();
            ExitCode::from(2)
        }
    }
}
