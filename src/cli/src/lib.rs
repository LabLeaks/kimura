/**
@module KIMURA
Organizes explicit, intent-bearing task work on top of JJ by separating edge routing, guarded runtime transitions, durable task meaning, and substrate adapters.
*/
// @fileimplements KIMURA
pub mod cli;
pub mod test_support;

mod acceptance;
mod acceptance_types;
mod active_session_registry;
mod codex_app_server;
mod commands;
mod config;
mod editor;
mod error;
mod execution_auth;
mod init;
mod lease_registry;
mod lease_session;
mod local;
mod local_activation;
mod local_closeout;
mod local_do_activation;
mod local_execution;
mod local_try_activation;
mod local_try_archive;
mod local_types;
mod model;
mod presets;
mod recovery;
mod render;
mod review_artifact;
mod review_packet;
mod review_signing;
mod rollup;
mod session_binding;
mod shell;
mod state;
mod task_contract;
pub mod task_environment_runtime;
mod task_graph;
mod task_history;
mod task_ids;
mod task_launch;
mod task_launch_types;
mod task_lifecycle;
mod task_runtime;
mod task_status;
mod task_store;
mod task_types;
mod task_view;
mod task_workspace;
mod template;
mod vcs;
mod watch;
mod wire;
mod workflow_authority;
mod workspace;
mod workspace_control_plane;
mod workspace_discovery;
mod workspace_lifecycle;
mod write_policy;
