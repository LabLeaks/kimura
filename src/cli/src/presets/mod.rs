/*
@module KIMURA.RUNTIME.TASK_LAUNCH.PRESETS
Will own named `work` and `review` launch presets that expand internally to concrete shell commands plus any prepared task-context artifacts.
*/
// @fileimplements KIMURA.RUNTIME.TASK_LAUNCH.PRESETS
pub(crate) mod codex;
pub(crate) mod codex_exec;
pub(crate) mod codex_session;
pub(crate) mod editor;
pub(crate) mod shell;

use crate::error::{Result, TaskStateError};
use crate::local_types::TaskStartResult;
use crate::task_launch_types::{TaskLaunchResult, TaskLaunchSurface};

pub(crate) fn prepare_preset_launch(
    surface: TaskLaunchSurface,
    preset: &str,
    activation: TaskStartResult,
    env: Vec<(String, String)>,
) -> Result<TaskLaunchResult> {
    match preset.trim() {
        "codex-review" if surface != TaskLaunchSurface::Review => {
            Err(TaskStateError::UnsupportedTaskLaunchPreset {
                task_id: activation.task.id.clone(),
                surface: surface.as_str().to_string(),
                preset: "codex-review".to_string(),
            }
            .into())
        }
        "codex-review" => codex_session::prepare_review_launch(surface, activation, env),
        "codex-work" if surface != TaskLaunchSurface::Work => {
            Err(TaskStateError::UnsupportedTaskLaunchPreset {
                task_id: activation.task.id.clone(),
                surface: surface.as_str().to_string(),
                preset: "codex-work".to_string(),
            }
            .into())
        }
        "codex-work" => codex_session::prepare_work_launch(surface, activation, env),
        "editor" => editor::prepare_launch(surface, activation, env),
        "shell" => shell::prepare_launch(surface, activation, env),
        preset => Err(TaskStateError::UnsupportedTaskLaunchPreset {
            task_id: activation.task.id.clone(),
            surface: surface.as_str().to_string(),
            preset: preset.to_string(),
        }
        .into()),
    }
}
