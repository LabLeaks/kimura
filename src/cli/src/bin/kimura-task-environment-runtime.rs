// @fileimplements KIMURA.RUNTIME.TASK_LAUNCH.TASK_ENVIRONMENT_RUNTIME
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match kimura::task_environment_runtime::run_task_environment_runtime_with_args(&args) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(1)
        }
    }
}
