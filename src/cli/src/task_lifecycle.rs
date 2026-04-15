/**
@module KIMURA.DOMAIN.TASK_LIFECYCLE
Owns exceptional task-level mutations like `fork` and `cancel`, including the explicit policy for how task workspaces are seeded or cleared when task existence and lineage change.
*/
// @implements KIMURA.DOMAIN.TASK_LIFECYCLE
use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::error::{Result, TaskStateError};
use crate::lease_registry::load_active_task_workspace_lease;
use crate::model::{CancelResult, KimuraConfig, TaskForkResult};
use crate::task_contract::fork_task_contract_copy;
use crate::task_graph::load_fork_descendant_task_ids;
use crate::task_ids::{archived_tasks_dir, next_task_id};
use crate::task_runtime::clear_task_runtime_bindings_for_cancel;
use crate::task_store::{
    delete_task_file, load_task, parse_task_file, resolve_task_path, write_task_file,
};
use crate::task_workspace::{
    cleanup_managed_workspace, default_task_workspace_name, ensure_managed_workspace_ignore_entry,
    managed_workspace_path,
};
use crate::vcs::{
    current_jj_change_id_in, jj_duplicate_change, jj_edit_change, jj_restore_from_revision,
    workspace_root_for,
};
use crate::workspace::{
    apply_workspace_permission_friction, clear_workspace_permission_friction,
    sync_directory_contents,
};

fn should_skip_fork_workspace_entry(path: &Path) -> bool {
    matches!(path.file_name().and_then(|value| value.to_str()), Some(".jj"))
}

pub fn fork_task(
    repo_root: &Path,
    config: &KimuraConfig,
    source_task_id: &str,
) -> Result<TaskForkResult> {
    let mut source = load_task(repo_root, source_task_id)?;
    if source.jj.workspace.trim().is_empty() || source.jj.change_id.trim().is_empty() {
        return Err(TaskStateError::TaskMissingWorkspaceForFork { task_id: source.id }.into());
    }

    let source_workspace_root = workspace_root_for(repo_root, &source.jj.workspace)?;
    let source_is_active_lease_holder =
        load_active_task_workspace_lease(repo_root)?.is_some_and(|binding| {
            binding.workspace == source.jj.workspace
                && binding.workspace_root
                    == source_workspace_root
                        .canonicalize()
                        .unwrap_or_else(|_| source_workspace_root.clone())
                        .display()
                        .to_string()
                && binding.task_id == source.id
        });
    let should_reapply_source_friction =
        source_workspace_root != repo_root && !source_is_active_lease_holder;
    if should_reapply_source_friction {
        clear_workspace_permission_friction(repo_root, &source_workspace_root)?;
    }

    let result = (|| {
        let tasks_dir = repo_root.join(&config.tasks_directory);
        let forked_task_id = next_task_id(repo_root, &tasks_dir)?;
        let workspace_name = default_task_workspace_name(&forked_task_id);
        let workspace_root = managed_workspace_path(repo_root, &forked_task_id);
        ensure_managed_workspace_ignore_entry(repo_root)?;
        crate::vcs::jj_workspace_add(repo_root, &workspace_root, &workspace_name)?;
        let duplicated_change_id = jj_duplicate_change(&workspace_root, &source.jj.change_id)?;
        jj_edit_change(&workspace_root, &duplicated_change_id)?;
        jj_restore_from_revision(&workspace_root, &duplicated_change_id)?;
        sync_directory_contents(
            &source_workspace_root,
            &workspace_root,
            &should_skip_fork_workspace_entry,
        )?;

        let task_path = tasks_dir.join(format!("{forked_task_id}.toml"));
        let mut forked = fork_task_contract_copy(&source, task_path, forked_task_id);
        forked.jj.workspace = workspace_name;
        forked.jj.change_id = current_jj_change_id_in(&workspace_root)?;
        source.has_forks = true;
        write_task_file(&source)?;
        write_task_file(&forked)?;
        apply_workspace_permission_friction(repo_root, &workspace_root)?;

        Ok(TaskForkResult {
            source_task_id: source.id.clone(),
            task: forked,
            workspace_root,
        })
    })();

    if should_reapply_source_friction {
        apply_workspace_permission_friction(repo_root, &source_workspace_root)?;
    }

    result
}

fn task_has_execution_history(task: &crate::model::TaskFile) -> bool {
    !task.jj.change_id.is_empty()
        || !task.jj.workspace.is_empty()
        || task.has_forks
        || !task.do_history.is_empty()
        || !task.archived_tries.is_empty()
        || !task.closeout.accepted_at.is_empty()
        || !task.closeout.archived_at.is_empty()
        || !task.closeout.canceled_at.is_empty()
}

fn archive_canceled_task(tasks_dir: &Path, task: &mut crate::model::TaskFile) -> Result<PathBuf> {
    let archive_dir = archived_tasks_dir(tasks_dir);
    std::fs::create_dir_all(&archive_dir).map_err(|source| crate::error::KimuraError::Io {
        context: format!("creating {}", archive_dir.display()),
        source,
    })?;

    let original_path = task.path.clone();
    task.status = crate::model::TaskStatus::Canceled;
    task.closeout.canceled_at = Utc::now().to_rfc3339();
    task.closeout.archived_at = task.closeout.canceled_at.clone();

    let archive_path = archive_dir.join(format!("{}.toml", task.id));
    task.path = archive_path.clone();
    write_task_file(task)?;
    delete_task_file(&original_path)?;
    Ok(archive_path)
}

fn cancel_single_task(
    repo_root: &Path,
    tasks_dir: &Path,
    task_id: &str,
    no_archive: bool,
    force: bool,
    force_archive: bool,
) -> Result<CancelResult> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    let fork_descendants = load_fork_descendant_task_ids(tasks_dir, &task.id)?;
    if no_archive && !force && !fork_descendants.is_empty() {
        return Err(TaskStateError::ForkSourceNoArchiveRequiresForce {
            task_id: task.id.clone(),
        }
        .into());
    }
    let cleared_workspaces = clear_task_runtime_bindings_for_cancel(repo_root, &task.id, force)?;
    for workspace_name in &cleared_workspaces {
        cleanup_managed_workspace(repo_root, workspace_name)?;
    }

    let has_history = task_has_execution_history(&task);
    let deleted = no_archive || (!has_history && !force_archive);
    let archive_path = if deleted {
        delete_task_file(&task_path)?;
        None
    } else {
        Some(archive_canceled_task(tasks_dir, &mut task)?)
    };

    Ok(CancelResult {
        task_id: task.id.clone(),
        deleted,
        archived: archive_path.is_some(),
        task_path,
        archive_path,
        cleared_workspaces,
        cascaded_task_ids: Vec::new(),
    })
}

pub(crate) fn cancel_task(
    repo_root: &Path,
    config: &KimuraConfig,
    task_id: &str,
    no_archive: bool,
    force: bool,
) -> Result<CancelResult> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let cascaded_task_ids = crate::task_graph::descendant_task_ids_postorder(&tasks_dir, task_id)?;
    let mut descendant_archived = false;
    for descendant_id in &cascaded_task_ids {
        let descendant_result = cancel_single_task(
            repo_root,
            &tasks_dir,
            descendant_id,
            no_archive,
            force,
            false,
        )?;
        descendant_archived |= descendant_result.archived;
    }

    let mut result = cancel_single_task(
        repo_root,
        &tasks_dir,
        task_id,
        no_archive,
        force,
        descendant_archived,
    )?;
    result.cascaded_task_ids = cascaded_task_ids;
    Ok(result)
}
