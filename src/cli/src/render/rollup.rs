/**
@module KIMURA.EDGE.RENDER.ROLLUP
Renders rollup results and provenance summaries for accepted task integration.
*/
// @fileimplements KIMURA.EDGE.RENDER.ROLLUP
use crate::model::RollupResult;

pub fn render_rollup_result(result: &RollupResult) -> String {
    let mut lines = vec![
        format!("Task rollup result: {}", result.rollup_id),
        format!("Included tasks: {}", result.task_ids.join(", ")),
        format!("Base: {}", result.base_revision),
        format!("Result change: {}", result.result_change_id),
        format!("Result commit: {}", result.result_commit_id),
        format!("Workspace: {}", result.workspace),
        format!("Workspace root: {}", result.workspace_root.display()),
        format!("Record: {}", result.record_path.display()),
    ];

    if let Some(target_task_id) = &result.target_task_id {
        lines.push(format!("Target task: {target_task_id}"));
    }

    lines.push("Archived tasks:".to_string());
    for task_id in &result.archived_task_ids {
        lines.push(format!("- {task_id}"));
    }
    lines.join("\n")
}
