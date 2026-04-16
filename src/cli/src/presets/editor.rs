/*
@module KIMURA.RUNTIME.TASK_LAUNCH.PRESETS.EDITOR
Will own named editor presets that launch configured editors in the prepared task workspace or on prepared review artifacts from that workspace.
*/
// @fileimplements KIMURA.RUNTIME.TASK_LAUNCH.PRESETS.EDITOR
use crate::editor::configured_editor_program;
use crate::error::{KimuraError, Result};
use crate::local_types::TaskStartResult;
use crate::task_launch_types::{
    SpawnedLaunchCommand, TaskLaunchAction, TaskLaunchKind, TaskLaunchResult, TaskLaunchSurface,
};

fn launch_target(
    surface: TaskLaunchSurface,
    activation: &TaskStartResult,
    env: &[(String, String)],
) -> Result<String> {
    if surface == TaskLaunchSurface::Review {
        if let Some((_, path)) = env
            .iter()
            .find(|(key, value)| key == "KIMURA_REVIEW_PACKET_PATH" && !value.trim().is_empty())
        {
            return Ok(path.clone());
        }
        return Err(KimuraError::ConfigShape(
            "review editor launch requires KIMURA_REVIEW_PACKET_PATH".to_string(),
        ));
    }
    Ok(activation.workspace_root.display().to_string())
}

pub(crate) fn prepare_launch(
    surface: TaskLaunchSurface,
    activation: TaskStartResult,
    env: Vec<(String, String)>,
) -> Result<TaskLaunchResult> {
    let (program, mut args) = configured_editor_program()?;
    args.push(launch_target(surface, &activation, &env)?);
    let command = SpawnedLaunchCommand {
        program,
        args,
        cwd: activation.workspace_root.clone(),
        env,
    };
    Ok(TaskLaunchResult {
        surface,
        activation,
        launch: TaskLaunchKind::Preset("editor".to_string()),
        action: TaskLaunchAction::SpawnCommand(command),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task_types::TaskFile;

    fn dummy_activation() -> TaskStartResult {
        let workspace_root = std::env::temp_dir().join("kimura-editor-launch-target");
        TaskStartResult {
            task: TaskFile::default(),
            workspace_root: workspace_root.clone(),
            session_id: "session-1".to_string(),
            session_credential_path: workspace_root.join("session.json"),
        }
    }

    // @verifies TASK_LAUNCH.PRESETS.EDITOR.REVIEW_REQUIRES_REVIEW_PACKET_PATH
    #[test]
    fn review_launch_target_requires_review_packet_path() {
        let error = launch_target(TaskLaunchSurface::Review, &dummy_activation(), &[])
            .expect_err("review launch should require review packet path");
        assert!(error
            .to_string()
            .contains("review editor launch requires KIMURA_REVIEW_PACKET_PATH"));
    }
}
