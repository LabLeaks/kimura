/**
@module KIMURA.DOMAIN.TASK_VIEW
Builds coherent task inspection read models so renderers do not stitch together runtime, domain, and substrate details ad hoc.
*/
// @fileimplements KIMURA.DOMAIN.TASK_VIEW
use std::path::Path;

use crate::error::Result;
use crate::local::inspect_local_state;
use crate::model::{LocalStatusResult, TaskFile, TaskStatus};
use crate::task_graph::{load_descendant_tasks, load_rolled_up_descendant_tasks};
use crate::task_store::load_task;
use crate::workspace_lifecycle::{active_task, paused_task};

#[derive(Debug, Clone)]
pub struct TaskListEntry {
    pub id: String,
    pub title: String,
    pub status: TaskStatus,
}

#[derive(Debug, Clone)]
pub struct TaskStatusView {
    pub task: TaskFile,
    pub local_status: LocalStatusResult,
    pub live_descendants: Vec<TaskListEntry>,
    pub rolled_up_descendants: Vec<TaskListEntry>,
}

#[derive(Debug, Clone)]
pub enum ActiveTaskStatusView {
    None,
    Paused(TaskStatusView),
    Active(TaskStatusView),
}

#[derive(Debug, Clone)]
pub struct TaskShowView {
    pub task: TaskFile,
    pub live_descendants: Vec<TaskListEntry>,
    pub rolled_up_descendants: Vec<TaskListEntry>,
}

fn task_list_entry(task: TaskFile) -> TaskListEntry {
    TaskListEntry {
        id: task.id,
        title: task.title,
        status: task.status,
    }
}

fn load_task_context_view(
    repo_root: &Path,
    workspace_name: &str,
    task: TaskFile,
) -> Result<TaskStatusView> {
    let live_descendants = load_descendant_tasks(repo_root, &task.id)?
        .into_iter()
        .map(task_list_entry)
        .collect();
    let rolled_up_descendants = load_rolled_up_descendant_tasks(repo_root, &task.id)?
        .into_iter()
        .map(task_list_entry)
        .collect();
    let local_status = inspect_local_state(repo_root, workspace_name)?;
    Ok(TaskStatusView {
        task,
        local_status,
        live_descendants,
        rolled_up_descendants,
    })
}

pub fn load_active_task_status_view(
    repo_root: &Path,
    workspace_name: &str,
) -> Result<ActiveTaskStatusView> {
    if let Some(task) = active_task(repo_root, workspace_name)? {
        return Ok(ActiveTaskStatusView::Active(load_task_context_view(
            repo_root,
            workspace_name,
            task,
        )?));
    }
    if let Some(task) = paused_task(repo_root, workspace_name)? {
        return Ok(ActiveTaskStatusView::Paused(load_task_context_view(
            repo_root,
            workspace_name,
            task,
        )?));
    }
    Ok(ActiveTaskStatusView::None)
}

pub fn load_task_show_view(repo_root: &Path, task_id: &str) -> Result<TaskShowView> {
    let task = load_task(repo_root, task_id)?;
    let live_descendants = load_descendant_tasks(repo_root, &task.id)?
        .into_iter()
        .map(task_list_entry)
        .collect();
    let rolled_up_descendants = load_rolled_up_descendant_tasks(repo_root, &task.id)?
        .into_iter()
        .map(task_list_entry)
        .collect();
    Ok(TaskShowView {
        task,
        live_descendants,
        rolled_up_descendants,
    })
}
