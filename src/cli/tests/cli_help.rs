/**
@module KIMURA.TESTS.CLI
Integration tests that verify top-level CLI help rendering.
*/
// @fileimplements KIMURA.TESTS.CLI
mod common;

use common::*;

// @verifies LIFECYCLE.CLI.TOP_LEVEL_HELP_RENDERS_COMMAND_USAGE
#[test]
fn top_level_help_renders_command_usage() {
    let cwd = unique_temp_dir("cli-help");

    let output = run_cli(&cwd, &["--help"]);
    assert!(output.status.success(), "{}", combined_output(&output));

    let rendered = combined_output(&output);
    assert!(rendered.contains("Usage: kimura <COMMAND>"));
    assert!(rendered.contains("Commands:"));
    assert!(rendered.contains("task"));
    assert!(rendered.contains("template"));
    assert!(rendered.contains("watch"));
}
