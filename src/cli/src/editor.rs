/**
@module KIMURA.SUBSTRATE.EDITOR_PROGRAM
Resolves the user's preferred editor command for places that intentionally spawn a fresh editor subprocess.
*/
// @fileimplements KIMURA.SUBSTRATE.EDITOR_PROGRAM
use std::path::Path;
use std::process::Command;

use crate::error::{CommandError, KimuraError, Result};

pub fn configured_editor_program() -> Result<(String, Vec<String>)> {
    let editor = std::env::var("VISUAL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            std::env::var("EDITOR")
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .ok_or(KimuraError::EditorNotConfigured)?;
    let mut argv = shell_words::split(&editor)
        .map_err(|err| KimuraError::ConfigShape(format!("invalid VISUAL/EDITOR command: {err}")))?;
    if argv.is_empty() {
        return Err(KimuraError::EditorNotConfigured);
    }
    let program = argv.remove(0);
    Ok((program, argv))
}

pub fn open_in_editor(path: &Path) -> Result<()> {
    let (program, argv) = configured_editor_program()?;
    let status = Command::new(&program)
        .args(&argv)
        .arg(path)
        .status()
        .map_err(|source| CommandError::Spawn {
            program: format!("{program} {}", path.display()),
            source,
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(CommandError::Failed {
            program: format!("{program} {}", path.display()),
            stderr: format!(" (exit {status})"),
        }
        .into())
    }
}
