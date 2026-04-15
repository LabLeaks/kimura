/**
@module KIMURA.EDGE.CLI.BOOTSTRAP
Bootstraps the compiled binary into the top-level CLI dispatcher so process setup stays minimal and policy-free.
*/
// @fileimplements KIMURA.EDGE.CLI.BOOTSTRAP
use std::process::ExitCode;

fn main() -> ExitCode {
    kimura::cli::run_from_env()
}
