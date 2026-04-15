/**
@module KIMURA.EDGE.COMMANDS.INIT
Initialization command edge handler that translates CLI init flags into repo-bootstrap calls.
*/
// @implements KIMURA.EDGE.COMMANDS.INIT
use std::env;
use std::process::ExitCode;

use clap::Args;

use crate::error::{KimuraError, Result};
use crate::init::{run_init, InitOptions, InitProfile, InitVcsMode};
use crate::render::render_init_result;

#[derive(Debug, Args)]
pub struct InitArgs {
    #[arg(long, value_enum, default_value_t = InitProfile::Adopter)]
    pub profile: InitProfile,

    #[arg(long = "codex")]
    pub with_codex: bool,

    #[arg(long = "repo-id")]
    pub repo_id: Option<String>,

    #[arg(long = "vcs", value_enum)]
    pub vcs_mode: Option<InitVcsMode>,
}

pub fn run(args: InitArgs) -> Result<ExitCode> {
    let options = InitOptions {
        profile: args.profile,
        with_codex: args.with_codex,
        repo_id: args.repo_id,
        vcs_mode: args.vcs_mode,
    };
    let current_dir = env::current_dir().map_err(|source| KimuraError::Io {
        context: "reading current directory".to_string(),
        source,
    })?;
    let result = run_init(&current_dir, &options)?;
    println!("{}", render_init_result(&result));
    Ok(ExitCode::SUCCESS)
}
