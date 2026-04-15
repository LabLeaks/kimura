use std::process::ExitCode;

mod acceptance;
mod audit;
mod cli;
mod commands;
mod config;
mod execution_auth;
mod error;
mod init;
mod lease_registry;
mod lease_session;
mod local;
mod local_execution;
mod model;
mod acceptance_types;
mod local_types;
mod render;
mod recovery;
mod rollup;
mod shell;
mod state;
mod task_history;
mod task_contract;
mod task_graph;
mod task_lifecycle;
mod task_ids;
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
