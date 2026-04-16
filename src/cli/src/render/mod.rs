/**
@area KIMURA.EDGE.RENDER
Formats read models and transition outcomes for humans without re-deriving runtime or domain policy.
*/
/**
@module KIMURA.EDGE.RENDER.REGISTRY
Collects the concrete renderer modules so presentation stays organized while each render surface keeps its own boundary.
*/
// @fileimplements KIMURA.EDGE.RENDER.REGISTRY
mod acceptance;
mod errors;
mod init;
mod local;
mod rollup;
mod runtime;
mod task;
mod task_launch;
mod task_view;
mod task_view_projection;
mod template;
mod watch;

pub use acceptance::{render_accept_result, render_check_result, render_review_packet};
pub use errors::render_error;
pub use init::render_init_result;
pub use local::{
    render_do_command_result, render_done_command_result, render_try_command_result,
    render_undo_command_result,
};
pub use rollup::render_rollup_result;
pub use runtime::render_linux_bwrap_helper_install_result;
pub use task::{
    render_task_create_result, render_task_fork_result, render_task_pause_result,
    render_task_resume_result, render_task_start_result,
};
pub use task_launch::render_task_launch_result;
pub use task_view::{
    render_active_task_status, render_cancel_result, render_no_active_task_status,
    render_paused_task_status, render_task_show,
};
pub use template::{
    render_template_created_message, render_template_list, render_template_opening_message,
    render_template_resolved_message,
};
pub use watch::{render_watch_start_result, render_watch_status, render_watch_stop_result};
