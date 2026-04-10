use std::env;
use std::process::ExitCode;

use crate::error::{Result, TjjError};
use crate::init::{parse_init_args, run_init};

pub fn run(args: &[String]) -> Result<ExitCode> {
    let options = parse_init_args(args)?;
    let current_dir = env::current_dir().map_err(|source| TjjError::Io {
        context: "reading current directory".to_string(),
        source,
    })?;
    let result = run_init(&current_dir, &options)?;
    println!("Initialized tjj repo: {}", result.repo_id);
    println!("Repo root: {}", result.repo_root.display());
    println!("Profile: {}", result.profile.as_str());
    println!(
        "Codex scaffolded: {}",
        if result.codex_scaffolded { "yes" } else { "no" }
    );
    println!("VCS: {}", result.vcs_action);
    Ok(ExitCode::SUCCESS)
}
