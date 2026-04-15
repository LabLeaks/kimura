/**
@module KIMURA.EDGE.CLI.BOOTSTRAP
Process bootstrap that assembles the compiled kimura binary and enters the top-level CLI dispatcher.
*/
// @implements KIMURA.EDGE.CLI.BOOTSTRAP
use std::process::ExitCode;

mod acceptance;
mod acceptance_types;
mod cli;
mod commands;
mod config;
mod error;
mod execution_auth;
mod init;
mod lease_registry;
mod lease_session;
mod local;
mod local_execution;
mod local_types;
mod model;
mod recovery;
mod render;
mod review_artifact;
mod rollup;
mod shell;
mod state;
mod task_contract;
mod task_graph;
mod task_history;
mod task_ids;
mod task_lifecycle;
mod task_runtime;
mod task_store;
mod task_types;
mod task_view;
mod task_workspace;
mod template;
mod vcs;
mod watch;
mod wire;
mod workspace;
mod workspace_lifecycle;

fn main() -> ExitCode {
    cli::run_from_env()
}
