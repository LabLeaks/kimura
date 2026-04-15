/**
@module KIMURA.EDGE.RENDER.INIT
Renders repo initialization outcomes for the user-facing CLI edge.
*/
// @implements KIMURA.EDGE.RENDER.INIT
use crate::init::InitResult;

pub fn render_init_result(result: &InitResult) -> String {
    [
        format!("Initialized kimura repo: {}", result.repo_id),
        format!("Repo root: {}", result.repo_root.display()),
        format!("Profile: {}", result.profile.as_str()),
        format!(
            "Codex scaffolded: {}",
            if result.codex_scaffolded { "yes" } else { "no" }
        ),
        format!("VCS: {}", result.vcs_action),
    ]
    .join("\n")
}
