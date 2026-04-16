/**
@module KIMURA.DOMAIN.ROLLUP
Integrates accepted task outcomes back into JJ while preserving task identity, lineage rules, and local-only rollup semantics.
*/
// @fileimplements KIMURA.DOMAIN.ROLLUP
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::config::load_repo_config;
use crate::error::{KimuraError, Result, TaskStateError};
use crate::execution_auth::{clear_execution_authorization, grant_system_execution_authorization};
use crate::model::LocalMode;
use crate::model::{KimuraConfig, RollupRecord, RollupResult, TaskFile, TaskStatus};
use crate::task_graph::{fork_family_root_id, load_descendant_tasks};
use crate::task_ids::archived_tasks_dir;
use crate::task_store::{archive_task_file, load_task, parse_task_file, resolve_task_path};
use crate::task_workspace::{
    cleanup_managed_workspace, ensure_managed_workspace_ignore_entry,
    managed_workspace_path_for_name,
};
use crate::vcs::{
    current_jj_change_id_in, current_jj_commit_id_in, jj_duplicate_change, jj_edit_change,
    jj_new_change, jj_squash_into, jj_workspace_add,
};
use crate::wire::RollupRecordDto;
use crate::wire::WorkspaceStateDto;
use crate::workspace::{read_workspace_state, workspace_state_path, write_workspace_state};
use crate::workspace_control_plane::{
    apply_workspace_permission_friction, clear_workspace_permission_friction,
};
use crate::workspace_discovery::workspace_root_for;
use crate::workspace_lifecycle::ensure_task_home_binding;

fn rollups_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("rollups")
}

fn managed_rollup_workspace_path(repo_root: &Path, rollup_id: &str) -> PathBuf {
    managed_workspace_path_for_name(repo_root, &format!("rollup-{rollup_id}"))
}

fn new_rollup_id(task_ids: &[String]) -> String {
    let timestamp = Utc::now().format("%Y%m%dT%H%M%S%3fZ");
    format!("{timestamp}-{}", task_ids.join("-"))
}

fn write_rollup_record(repo_root: &Path, record: &RollupRecord) -> Result<PathBuf> {
    let dir = rollups_dir(repo_root);
    fs::create_dir_all(&dir).map_err(|source| KimuraError::Io {
        context: format!("creating {}", dir.display()),
        source,
    })?;
    let path = dir.join(format!("{}.toml", record.id));
    let rendered = toml::to_string(&RollupRecordDto::from(record)).map_err(|source| {
        KimuraError::TomlSerialize {
            context: format!("rollup record {}", path.display()),
            source,
        }
    })?;
    fs::write(&path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })?;
    Ok(path)
}

fn load_selected_tasks(repo_root: &Path, task_ids: &[String]) -> Result<Vec<TaskFile>> {
    let mut seen = BTreeSet::new();
    let mut tasks = Vec::new();
    for task_id in task_ids {
        if !seen.insert(task_id.clone()) {
            return Err(TaskStateError::DuplicateRollupTask {
                task_id: task_id.clone(),
            }
            .into());
        }
        let task = load_task(repo_root, task_id)?;
        if task.status != TaskStatus::Accepted {
            return Err(TaskStateError::TaskNotAcceptedForRollup {
                task_id: task.id.clone(),
                status: task.status.to_string(),
            }
            .into());
        }
        if task.jj.change_id.trim().is_empty() {
            return Err(TaskStateError::TaskMissingJjChange {
                task_id: task.id.clone(),
            }
            .into());
        }
        tasks.push(task);
    }
    Ok(tasks)
}

fn validate_rollup_selection(repo_root: &Path, tasks: &[TaskFile]) -> Result<()> {
    let selected_ids = tasks
        .iter()
        .map(|task| task.id.clone())
        .collect::<BTreeSet<_>>();
    let mut selected_by_lineage: BTreeSet<String> = BTreeSet::new();
    for task in tasks {
        let lineage_id = fork_family_root_id(repo_root, &task.id)?;
        let selected_in_lineage = tasks
            .iter()
            .filter(|candidate| {
                selected_ids.contains(&candidate.id)
                    && fork_family_root_id(repo_root, &candidate.id)
                        .map(|candidate_lineage| candidate_lineage == lineage_id)
                        .unwrap_or(false)
            })
            .map(|candidate| candidate.id.clone())
            .collect::<Vec<_>>();
        if selected_in_lineage.len() > 1 && selected_by_lineage.insert(lineage_id.clone()) {
            return Err(TaskStateError::RollupSelectionForkLineageConflict {
                lineage_id,
                task_ids: selected_in_lineage.join(", "),
            }
            .into());
        }

        let descendants = load_descendant_tasks(repo_root, &task.id)?;
        if !descendants.is_empty() {
            let ids = descendants
                .iter()
                .map(|child| child.id.clone())
                .collect::<Vec<_>>();
            return Err(TaskStateError::UnrolledDescendants {
                task_id: task.id.clone(),
                descendant_ids: ids.join(", "),
            }
            .into());
        }

        let mut ancestor_id = task.parent_task.clone();
        while !ancestor_id.is_empty() {
            // This should be unreachable under normal kimura lifecycle rules because
            // parents cannot be accepted while descendants remain live. Keep the
            // guard anyway so out-of-band task-file mutation or other unwatched
            // state corruption fails explicitly instead of producing a nonsense
            // rollup selection.
            if selected_ids.contains(&ancestor_id) {
                return Err(TaskStateError::RollupSelectionAncestorConflict {
                    ancestor_id,
                    descendant_id: task.id.clone(),
                }
                .into());
            }
            ancestor_id = load_task(repo_root, &ancestor_id)?.parent_task;
        }
    }
    Ok(())
}

fn common_parent_id(tasks: &[TaskFile]) -> Option<String> {
    let mut parents = tasks.iter().map(|task| task.parent_task.clone());
    let first = parents.next()?;
    if first.trim().is_empty() {
        return None;
    }
    if parents.all(|parent| parent == first) {
        Some(first)
    } else {
        None
    }
}

fn rollup_message(task_ids: &[String]) -> String {
    format!("kimura rollup: {}", task_ids.join(", "))
}

fn rollup_source_change_id(task: &TaskFile) -> &str {
    task.do_history
        .last()
        .map(|checkpoint| checkpoint.change_id.as_str())
        .filter(|change_id| !change_id.trim().is_empty())
        .unwrap_or(task.jj.change_id.as_str())
}

fn roll_into_revision(
    workspace_root: &Path,
    target_revision: &str,
    tasks: &[TaskFile],
) -> Result<()> {
    jj_edit_change(workspace_root, target_revision)?;
    for task in tasks {
        let duplicate_id = jj_duplicate_change(workspace_root, rollup_source_change_id(task))?;
        jj_squash_into(workspace_root, &duplicate_id, target_revision)?;
    }
    Ok(())
}

fn archive_selected_tasks(
    repo_root: &Path,
    tasks_dir: &Path,
    task_ids: &[String],
    rollup_id: &str,
) -> Result<Vec<String>> {
    let mut archived = Vec::new();
    for task_id in task_ids {
        archive_task_for_rollup(repo_root, tasks_dir, task_id, rollup_id)?;
        archived.push(task_id.clone());
    }
    Ok(archived)
}

fn archive_task_for_rollup(
    repo_root: &Path,
    tasks_dir: &Path,
    task_id: &str,
    rollup_id: &str,
) -> Result<PathBuf> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    let mut task = parse_task_file(&task_path)?;
    crate::task_runtime::clear_task_runtime_bindings(repo_root, &task.id)?;
    if !task.jj.workspace.trim().is_empty() {
        cleanup_managed_workspace(repo_root, &task.jj.workspace)?;
    }
    let archive_dir = archived_tasks_dir(tasks_dir);

    let archived_at = Utc::now().to_rfc3339();
    let original_path = task.path.clone();
    task.status = TaskStatus::RolledUp;
    task.closeout.archived_at = archived_at.clone();
    task.closeout.rolled_up_at = archived_at;
    task.closeout.rollup_id = rollup_id.to_string();

    let archive_path = archive_dir.join(format!("{}.toml", task.id));
    task.path = archive_path.clone();
    archive_task_file(&task, &original_path)
}

fn rollup_into_parent(
    repo_root: &Path,
    config: &KimuraConfig,
    parent_id: &str,
    tasks: &[TaskFile],
    task_ids: &[String],
    rollup_id: &str,
) -> Result<RollupResult> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let parent = ensure_task_home_binding(repo_root, parent_id)?;
    if parent.status == TaskStatus::Accepted {
        return Err(TaskStateError::RollupIntoAcceptedParent {
            parent_task_id: parent.id,
        }
        .into());
    }

    let workspace_root = workspace_root_for(repo_root, &parent.jj.workspace)?;

    let parent_workspace_state =
        read_workspace_state(&workspace_state_path(repo_root, &parent.jj.workspace))?;
    let state_path = workspace_state_path(repo_root, &parent.jj.workspace);
    let should_restore_friction = parent_workspace_state.paused;
    if parent_workspace_state.paused {
        write_workspace_state(
            &state_path,
            &WorkspaceStateDto {
                task_id: parent.id.clone(),
                paused: false,
            },
        )?;
    }
    clear_workspace_permission_friction(repo_root, &workspace_root)?;
    if let Err(error) = grant_system_execution_authorization(
        repo_root,
        &parent.jj.workspace,
        &workspace_root,
        &parent.id,
        "rollup accepted child tasks into parent",
        LocalMode::Do,
    ) {
        if parent_workspace_state.paused {
            let _ = write_workspace_state(&state_path, &parent_workspace_state);
        }
        if should_restore_friction {
            let _ = apply_workspace_permission_friction(repo_root, &workspace_root);
        }
        return Err(error);
    }
    let roll_result = (|| -> Result<(String, String)> {
        roll_into_revision(&workspace_root, &parent.jj.change_id, tasks)?;
        let result_change_id = current_jj_change_id_in(&workspace_root)?;
        let result_commit_id = current_jj_commit_id_in(&workspace_root)?;
        jj_new_change(&workspace_root, "@", None)?;
        ensure_task_home_binding(repo_root, &parent.id)?;
        Ok((result_change_id, result_commit_id))
    })();
    let clear_auth_result = clear_execution_authorization(repo_root, &parent.jj.workspace);
    if parent_workspace_state.paused {
        let _ = write_workspace_state(&state_path, &parent_workspace_state);
    }
    if should_restore_friction {
        apply_workspace_permission_friction(repo_root, &workspace_root)?;
    }
    if let Err(error) = clear_auth_result {
        roll_result?;
        return Err(error);
    }
    let (result_change_id, result_commit_id) = roll_result?;
    let record = RollupRecord {
        id: rollup_id.to_string(),
        task_ids: task_ids.to_vec(),
        target_task_id: parent.id.clone(),
        base_revision: parent.jj.change_id.clone(),
        result_change_id: result_change_id.clone(),
        result_commit_id: result_commit_id.clone(),
        workspace: parent.jj.workspace.clone(),
        workspace_root: workspace_root.display().to_string(),
        created_at: Utc::now().to_rfc3339(),
    };
    let record_path = write_rollup_record(repo_root, &record)?;
    let archived_task_ids = archive_selected_tasks(repo_root, &tasks_dir, task_ids, rollup_id)?;
    Ok(RollupResult {
        rollup_id: rollup_id.to_string(),
        task_ids: task_ids.to_vec(),
        target_task_id: Some(parent.id),
        base_revision: record.base_revision,
        result_change_id,
        result_commit_id,
        workspace: record.workspace,
        workspace_root,
        record_path,
        archived_task_ids,
    })
}

fn rollup_onto_base(
    repo_root: &Path,
    config: &KimuraConfig,
    tasks: &[TaskFile],
    task_ids: &[String],
    rollup_id: &str,
    base_revision: &str,
) -> Result<RollupResult> {
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let workspace_name = format!("rollup-{rollup_id}");
    let workspace_root = managed_rollup_workspace_path(repo_root, rollup_id);
    ensure_managed_workspace_ignore_entry(repo_root)?;
    jj_workspace_add(repo_root, &workspace_root, &workspace_name)?;
    let roll_result = (|| -> Result<(String, String)> {
        jj_new_change(
            &workspace_root,
            base_revision,
            Some(&rollup_message(task_ids)),
        )?;
        let target_revision = current_jj_change_id_in(&workspace_root)?;
        roll_into_revision(&workspace_root, &target_revision, tasks)?;
        Ok((
            current_jj_change_id_in(&workspace_root)?,
            current_jj_commit_id_in(&workspace_root)?,
        ))
    })();
    if let Err(error) = cleanup_managed_workspace(repo_root, &workspace_name) {
        if roll_result.is_ok() {
            return Err(error);
        }
    }
    let (result_change_id, result_commit_id) = roll_result?;
    let record = RollupRecord {
        id: rollup_id.to_string(),
        task_ids: task_ids.to_vec(),
        target_task_id: String::new(),
        base_revision: base_revision.to_string(),
        result_change_id: result_change_id.clone(),
        result_commit_id: result_commit_id.clone(),
        workspace: workspace_name.clone(),
        workspace_root: workspace_root.display().to_string(),
        created_at: Utc::now().to_rfc3339(),
    };
    let record_path = write_rollup_record(repo_root, &record)?;
    let archived_task_ids = archive_selected_tasks(repo_root, &tasks_dir, task_ids, rollup_id)?;

    Ok(RollupResult {
        rollup_id: rollup_id.to_string(),
        task_ids: task_ids.to_vec(),
        target_task_id: None,
        base_revision: base_revision.to_string(),
        result_change_id,
        result_commit_id,
        workspace: workspace_name,
        workspace_root,
        record_path,
        archived_task_ids,
    })
}

pub fn execute_rollup(
    repo_root: &Path,
    task_ids: &[String],
    onto: Option<&str>,
) -> Result<RollupResult> {
    let config = load_repo_config(repo_root)?;
    let tasks = load_selected_tasks(repo_root, task_ids)?;
    validate_rollup_selection(repo_root, &tasks)?;
    let ordered_task_ids = tasks.iter().map(|task| task.id.clone()).collect::<Vec<_>>();
    let rollup_id = new_rollup_id(&ordered_task_ids);

    if let Some(parent_id) = common_parent_id(&tasks) {
        return rollup_into_parent(
            repo_root,
            &config,
            &parent_id,
            &tasks,
            &ordered_task_ids,
            &rollup_id,
        );
    }

    let base_revision = onto.unwrap_or(&config.rollup_base);
    rollup_onto_base(
        repo_root,
        &config,
        &tasks,
        &ordered_task_ids,
        &rollup_id,
        base_revision,
    )
}
