use std::env;

/**
@module KIMURA.SUBSTRATE.SHELL_PROGRAM
Resolves the user's preferred shell program for places that intentionally spawn a fresh shell subprocess.
*/
// @fileimplements KIMURA.SUBSTRATE.SHELL_PROGRAM
pub fn program_shell() -> String {
    env::var("SHELL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "/bin/sh".to_string())
}
