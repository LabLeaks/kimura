/**
@module KIMURA.EDGE.RENDER.RUNTIME
Renders runtime setup results for humans.
*/
// @fileimplements KIMURA.EDGE.RENDER.RUNTIME
use crate::task_environment_runtime::InstallLinuxBubblewrapHelperResult;

pub fn render_linux_bwrap_helper_install_result(
    result: &InstallLinuxBubblewrapHelperResult,
) -> String {
    [
        "Installed Linux bubblewrap helper".to_string(),
        format!("Source: {}", result.source_path.display()),
        format!("Target: {}", result.target_path.display()),
    ]
    .join("\n")
}
