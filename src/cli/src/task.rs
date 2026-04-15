use std::path::Path;

use crate::error::{Result, TaskStateError};
use crate::lease_registry::load_active_task_workspace_lease;
use crate::model::{KimuraConfig, TaskForkResult};
use crate::task_contract::fork_task_contract_copy;
use crate::task_store::{load_task, next_task_id, write_task_file};
use crate::task_workspace::{
    default_task_workspace_name, ensure_managed_workspace_ignore_entry, managed_workspace_path,
};
use crate::vcs::{
    current_jj_change_id_in, jj_duplicate_change, jj_edit_change, jj_restore_from_revision,
};
use crate::workspace::{
    apply_workspace_permission_friction, clear_workspace_permission_friction,
    mirror_workspace_contents, workspace_root_for,
};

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
    let source_is_active_lease_holder = load_active_task_workspace_lease(repo_root)?
        .is_some_and(|binding| {
            binding.workspace == source.jj.workspace
                && binding.workspace_root
                    == source_workspace_root
                        .canonicalize()
                        .unwrap_or_else(|_| source_workspace_root.clone())
                        .display()
                        .to_string()
                && binding.task_id == source.id
        });
    let should_reapply_source_friction = source_workspace_root != repo_root && !source_is_active_lease_holder;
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
        mirror_workspace_contents(&source_workspace_root, &workspace_root)?;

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
