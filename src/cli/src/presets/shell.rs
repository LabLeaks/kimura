/*
@module KIMURA.RUNTIME.TASK_LAUNCH.PRESETS.SHELL
Will own the named `shell` preset that launches a fresh interactive shell in the prepared task workspace context.
*/
// @fileimplements KIMURA.RUNTIME.TASK_LAUNCH.PRESETS.SHELL
use crate::error::Result;
use crate::local_types::TaskStartResult;
use crate::shell::program_shell;
use crate::task_launch_types::{
    SpawnedLaunchCommand, TaskLaunchAction, TaskLaunchKind, TaskLaunchResult, TaskLaunchSurface,
};

pub(crate) fn prepare_launch(
    surface: TaskLaunchSurface,
    activation: TaskStartResult,
    env: Vec<(String, String)>,
) -> Result<TaskLaunchResult> {
    let command = SpawnedLaunchCommand {
        program: program_shell(),
        args: Vec::new(),
        cwd: activation.workspace_root.clone(),
        env,
    };
    Ok(TaskLaunchResult {
        surface,
        activation,
        launch: TaskLaunchKind::Preset("shell".to_string()),
        action: TaskLaunchAction::SpawnCommand(command),
    })
}
