/**
@module KIMURA.EDGE.COMMANDS.SHELL
Shell command edge handlers that expose shell-integration initialization to the user-facing CLI.
*/
// @fileimplements KIMURA.EDGE.COMMANDS.SHELL
use std::io::IsTerminal;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::error::{KimuraError, Result};
use crate::shell::{current_executable_path, normalize_supported_shell_name, render_shell_init};

#[derive(Debug, Subcommand)]
pub enum ShellCommand {
    Init(ShellInitArgs),
}

#[derive(Debug, Clone, Copy)]
pub enum SupportedShell {
    Bash,
    Zsh,
}

impl SupportedShell {
    fn as_str(&self) -> &'static str {
        match self {
            SupportedShell::Bash => "bash",
            SupportedShell::Zsh => "zsh",
        }
    }
}

fn parse_supported_shell(raw: &str) -> std::result::Result<SupportedShell, String> {
    match normalize_supported_shell_name(raw) {
        Some("bash") => Ok(SupportedShell::Bash),
        Some("zsh") => Ok(SupportedShell::Zsh),
        _ => Err(format!("unsupported shell: {raw}")),
    }
}

#[derive(Debug, Args)]
pub struct ShellInitArgs {
    #[arg(value_parser = parse_supported_shell)]
    pub shell: SupportedShell,
}

pub fn run(command: ShellCommand) -> Result<ExitCode> {
    match command {
        ShellCommand::Init(args) => run_init(args),
    }
}

fn run_init(args: ShellInitArgs) -> Result<ExitCode> {
    let executable = current_executable_path();
    if executable.as_os_str().is_empty() {
        return Err(KimuraError::ConfigShape(
            "kimura shell init could not resolve the current executable path".to_string(),
        ));
    }
    if std::io::stdout().is_terminal() {
        eprintln!(
            "Add this to your shell startup: eval \"$({} shell init {})\"",
            executable.display(),
            args.shell.as_str()
        );
    }
    println!("{}", render_shell_init(args.shell.as_str(), &executable));
    Ok(ExitCode::SUCCESS)
}
