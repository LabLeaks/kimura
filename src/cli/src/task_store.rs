/**
@module KIMURA.SUBSTRATE.TASK_STORE
Reads and writes task files while validating immutable contract digests, but deliberately does not own workflow policy or lifecycle decisions.
*/
// @fileimplements KIMURA.SUBSTRATE.TASK_STORE
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use sha2::{Digest, Sha256};

use crate::config::load_repo_config;
use crate::error::{KimuraError, Result, TaskStateError};
use crate::model::TaskFile;
use crate::task_ids::archived_tasks_dir;
use crate::task_status::promote_planned_task_if_active;
use crate::wire::{TaskFileDto, TaskRuntimeStateDto};
use crate::workspace::repo_root_for_kimura_state_path;
use crate::workspace_control_plane::{
    clear_repo_task_contract_permission_friction, sync_repo_task_contract_permission_friction,
};

fn task_contract_digest(task: &TaskFile) -> Result<String> {
    let payload = serde_json::to_vec(&serde_json::json!({
        "id": task.id,
        "title": task.title,
        "parent_task": task.parent_task,
        "depends_on": task.depends_on,
        "description": task.description,
        "planned_work": task.planned_work,
        "work": {
            "preset": task.work.preset,
            "command": task.work.command,
            "task_environment_policy": task.work.task_environment_policy,
        },
        "review": {
            "preset": task.review.preset,
            "command": task.review.command,
            "task_environment_policy": task.review.task_environment_policy,
        },
        "context_refs": task.context.refs,
        "context_guidance": task.context.guidance,
        "managed_workspace_name": task.jj.workspace,
        "acceptance_contract": task.acceptance.iter().map(|item| serde_json::json!({
            "id": item.id,
            "item_type": item.item_type,
            "description": item.description,
            "command": item.command,
            "reviewer_profile": item.reviewer_profile,
        })).collect::<Vec<_>>(),
    }))
    .map_err(|source| KimuraError::JsonSerialize {
        context: format!("task contract {}", task.id),
        source,
    })?;
    Ok(hex::encode(Sha256::digest(payload)))
}

fn task_has_started_runtime_state(task: &TaskFile) -> bool {
    task.has_forks
        || task.status != crate::task_types::TaskStatus::Planned
        || !task.jj.change_id.trim().is_empty()
        || !task.do_history.is_empty()
        || !task.redoable_undone_do.id.trim().is_empty()
        || !task.redoable_undone_do.description.trim().is_empty()
        || !task.redoable_undone_do.workspace.trim().is_empty()
        || !task.redoable_undone_do.origin_commit_id.trim().is_empty()
        || !task.redoable_undone_do.change_id.trim().is_empty()
        || !task.redoable_undone_do.commit_id.trim().is_empty()
        || !task.redoable_undone_do.cleared_at.trim().is_empty()
        || !task.archived_tries.is_empty()
        || !task.check.digest.trim().is_empty()
        || !task.check.checked_at.trim().is_empty()
        || !task.closeout.accepted_at.trim().is_empty()
        || !task.closeout.archived_at.trim().is_empty()
        || !task.closeout.rolled_up_at.trim().is_empty()
        || !task.closeout.rollup_id.trim().is_empty()
        || !task.closeout.canceled_at.trim().is_empty()
        || task.closeout.landed
        || !task.closeout.notes.trim().is_empty()
        || task
            .acceptance
            .iter()
            .any(|item| item.status != crate::acceptance_types::AcceptanceStatus::Pending)
}

fn runtime_tasks_dir(repo_root: &Path) -> PathBuf {
    repo_root.join(".kimura").join("runtime").join("tasks")
}

fn runtime_state_path(repo_root: &Path, task_id: &str) -> PathBuf {
    runtime_tasks_dir(repo_root).join(format!("{task_id}.toml"))
}

fn task_runtime_state_path(task: &TaskFile) -> Option<PathBuf> {
    repo_root_for_kimura_state_path(&task.path)
        .map(|repo_root| runtime_state_path(&repo_root, &task.id))
}

fn load_task_runtime_state(path: &Path) -> Result<TaskRuntimeStateDto> {
    let raw = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    toml::from_str::<TaskRuntimeStateDto>(&raw).map_err(|source| KimuraError::TomlParse {
        path: path.to_path_buf(),
        source,
    })
}

fn write_task_contract_snapshot_in_cleared_scope(task: &TaskFile) -> Result<()> {
    let dto = TaskFileDto::from_contract_snapshot(task);
    let rendered = toml::to_string(&dto).map_err(|source| KimuraError::TomlSerialize {
        context: format!("task file {}", task.path.display()),
        source,
    })?;
    fs::write(&task.path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", task.path.display()),
        source,
    })
}

fn write_task_contract_snapshot(task: &TaskFile) -> Result<()> {
    let repo_root = repo_root_for_kimura_state_path(&task.path);
    if let Some(repo_root) = repo_root.as_deref() {
        clear_repo_task_contract_permission_friction(repo_root)?;
    }
    write_task_contract_snapshot_in_cleared_scope(task)?;
    if let Some(repo_root) = repo_root.as_deref() {
        sync_repo_task_contract_permission_friction(repo_root)?;
    }
    Ok(())
}

fn frozen_contract_snapshot_needs_refresh(task: &TaskFile) -> bool {
    let Ok(raw) = fs::read_to_string(&task.path) else {
        return true;
    };
    let Ok(dto) = toml::from_str::<TaskFileDto>(&raw) else {
        return true;
    };
    dto.contract_frozen_at != task.contract_frozen_at
        || dto.contract_digest != task.contract_digest
        || dto.has_forks
        || dto.status != crate::task_types::TaskStatus::Planned
        || !dto.jj.change_id.trim().is_empty()
        || !dto.do_history.is_empty()
        || !dto.redoable_undone_do.id.trim().is_empty()
        || !dto.redoable_undone_do.description.trim().is_empty()
        || !dto.redoable_undone_do.workspace.trim().is_empty()
        || !dto.redoable_undone_do.origin_commit_id.trim().is_empty()
        || !dto.redoable_undone_do.change_id.trim().is_empty()
        || !dto.redoable_undone_do.commit_id.trim().is_empty()
        || !dto.redoable_undone_do.cleared_at.trim().is_empty()
        || !dto.archived_tries.is_empty()
        || !dto.check.digest.trim().is_empty()
        || !dto.check.checked_at.trim().is_empty()
        || !dto.closeout.accepted_at.trim().is_empty()
        || !dto.closeout.archived_at.trim().is_empty()
        || !dto.closeout.rolled_up_at.trim().is_empty()
        || !dto.closeout.rollup_id.trim().is_empty()
        || !dto.closeout.canceled_at.trim().is_empty()
        || dto.closeout.landed
        || !dto.closeout.notes.trim().is_empty()
        || dto
            .acceptance
            .iter()
            .any(|item| item.status != crate::acceptance_types::AcceptanceStatus::Pending)
}

fn write_task_runtime_state(task: &TaskFile) -> Result<()> {
    let Some(path) = task_runtime_state_path(task) else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
            context: format!("creating {}", parent.display()),
            source,
        })?;
    }
    let dto = TaskRuntimeStateDto::from(task);
    let rendered = toml::to_string(&dto).map_err(|source| KimuraError::TomlSerialize {
        context: format!("task runtime {}", path.display()),
        source,
    })?;
    fs::write(&path, rendered).map_err(|source| KimuraError::Io {
        context: format!("writing {}", path.display()),
        source,
    })
}

fn validate_task_contract_digest(task: &TaskFile) -> Result<()> {
    if task.id.trim().is_empty() {
        return Ok(());
    }
    if task.contract_frozen_at.trim().is_empty() {
        if task.contract_digest.trim().is_empty() && !task_has_started_runtime_state(task) {
            return Ok(());
        }
        return Err(TaskStateError::TaskContractMutated {
            task_id: task.id.clone(),
        }
        .into());
    }
    if task.contract_digest.trim().is_empty() {
        return Err(TaskStateError::TaskContractMutated {
            task_id: task.id.clone(),
        }
        .into());
    }
    let computed = task_contract_digest(task)?;
    if task.contract_digest != computed {
        return Err(TaskStateError::TaskContractMutated {
            task_id: task.id.clone(),
        }
        .into());
    }
    Ok(())
}

fn stamp_or_validate_task_contract_digest(task: &mut TaskFile) -> Result<()> {
    if task.id.trim().is_empty() {
        return Ok(());
    }
    if task.contract_frozen_at.trim().is_empty() {
        if task.contract_digest.trim().is_empty() && !task_has_started_runtime_state(task) {
            task.contract_digest.clear();
            return Ok(());
        }
        return Err(TaskStateError::TaskContractMutated {
            task_id: task.id.clone(),
        }
        .into());
    }
    if task.contract_digest.trim().is_empty() {
        return Err(TaskStateError::TaskContractMutated {
            task_id: task.id.clone(),
        }
        .into());
    }
    validate_task_contract_digest(task)
}

pub(crate) fn freeze_task_contract(task: &mut TaskFile) -> Result<()> {
    if task.id.trim().is_empty() {
        return Ok(());
    }
    if task.contract_frozen_at.trim().is_empty() {
        task.contract_frozen_at = Utc::now().to_rfc3339();
    }
    task.contract_digest = task_contract_digest(task)?;
    Ok(())
}

pub(crate) fn resolve_task_path(repo_root: &Path, task_id: &str) -> Result<PathBuf> {
    let config = load_repo_config(repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    find_task_path_by_id(&tasks_dir, task_id)
}

pub(crate) fn load_task(repo_root: &Path, task_id: &str) -> Result<TaskFile> {
    let task_path = resolve_task_path(repo_root, task_id)?;
    parse_task_file(&task_path)
}

pub(crate) fn load_archived_task(repo_root: &Path, task_id: &str) -> Result<TaskFile> {
    let config = load_repo_config(repo_root)?;
    let tasks_dir = repo_root.join(&config.tasks_directory);
    let archive_dir = archived_tasks_dir(&tasks_dir);
    let task_path = find_task_path_by_id(&archive_dir, task_id)?;
    parse_task_file(&task_path)
}

pub(crate) fn load_task_or_archived(repo_root: &Path, task_id: &str) -> Result<TaskFile> {
    match load_task(repo_root, task_id) {
        Ok(task) => Ok(task),
        Err(KimuraError::TaskState(TaskStateError::NotFound { .. })) => {
            load_archived_task(repo_root, task_id)
        }
        Err(error) => Err(error),
    }
}

fn delete_task_file_in_cleared_scope(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_file(path).map_err(|source| KimuraError::Io {
            context: format!("removing {}", path.display()),
            source,
        })?;
    }
    Ok(())
}

pub(crate) fn delete_task_file(path: &Path) -> Result<()> {
    let repo_root = repo_root_for_kimura_state_path(path);
    if let Some(repo_root) = repo_root.as_deref() {
        clear_repo_task_contract_permission_friction(repo_root)?;
    }
    delete_task_file_in_cleared_scope(path)?;
    if let Some(repo_root) = repo_root.as_deref() {
        sync_repo_task_contract_permission_friction(repo_root)?;
    }
    Ok(())
}

pub(crate) fn archive_task_file(task: &TaskFile, original_path: &Path) -> Result<PathBuf> {
    let repo_root = repo_root_for_kimura_state_path(&task.path);
    if let Some(repo_root) = repo_root.as_deref() {
        clear_repo_task_contract_permission_friction(repo_root)?;
    }
    let result = (|| {
        let archive_dir = task.path.parent().ok_or_else(|| {
            KimuraError::ConfigShape(format!("missing parent for {}", task.path.display()))
        })?;
        fs::create_dir_all(archive_dir).map_err(|source| KimuraError::Io {
            context: format!("creating {}", archive_dir.display()),
            source,
        })?;
        let mut task = task.clone();
        stamp_or_validate_task_contract_digest(&mut task)?;
        if !task.contract_frozen_at.trim().is_empty() {
            if frozen_contract_snapshot_needs_refresh(&task) {
                write_task_contract_snapshot_in_cleared_scope(&task)?;
            }
            write_task_runtime_state(&task)?;
        } else {
            write_task_contract_snapshot_in_cleared_scope(&task)?;
        }
        delete_task_file_in_cleared_scope(original_path)?;
        Ok(task.path.clone())
    })();
    if let Some(repo_root) = repo_root.as_deref() {
        sync_repo_task_contract_permission_friction(repo_root)?;
    }
    result
}

pub(crate) fn parse_task_file_without_status_promotion(path: &Path) -> Result<TaskFile> {
    let raw = fs::read_to_string(path).map_err(|source| KimuraError::Io {
        context: format!("reading {}", path.display()),
        source,
    })?;
    let dto = toml::from_str::<TaskFileDto>(&raw).map_err(|source| KimuraError::TomlParse {
        path: path.to_path_buf(),
        source,
    })?;
    let task = dto.into_domain(path.to_path_buf());
    validate_task_contract_digest(&task)?;
    let mut task = task;
    if let Some(repo_root) = repo_root_for_kimura_state_path(path) {
        if !task.contract_frozen_at.trim().is_empty() {
            let runtime_path = runtime_state_path(&repo_root, &task.id);
            if runtime_path.exists() {
                load_task_runtime_state(&runtime_path)?.overlay_onto(&mut task);
            }
        }
    }
    Ok(task)
}

pub(crate) fn parse_task_file(path: &Path) -> Result<TaskFile> {
    let mut task = parse_task_file_without_status_promotion(path)?;
    if let Some(repo_root) = repo_root_for_kimura_state_path(path) {
        promote_planned_task_if_active(&repo_root, &mut task)?;
    }
    Ok(task)
}

pub(crate) fn find_task_path_by_id(tasks_dir: &Path, task_id: &str) -> Result<PathBuf> {
    let direct_path = tasks_dir.join(format!("{task_id}.toml"));
    if direct_path.exists() {
        return Ok(direct_path);
    }

    let mut matches = fs::read_dir(tasks_dir)
        .map_err(|source| KimuraError::Io {
            context: format!("reading {}", tasks_dir.display()),
            source,
        })?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            if name == format!("{task_id}.toml")
                || (name.starts_with(&format!("{task_id}-")) && name.ends_with(".toml"))
            {
                Some(path)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    matches.sort();
    if matches.is_empty() {
        Err(TaskStateError::NotFound {
            task_id: task_id.to_string(),
        }
        .into())
    } else if matches.len() > 1 {
        Err(TaskStateError::DuplicateId {
            task_id: task_id.to_string(),
        }
        .into())
    } else {
        Ok(matches.remove(0))
    }
}

pub(crate) fn write_task_file(task: &TaskFile) -> Result<()> {
    let mut task = task.clone();
    if let Some(repo_root) = repo_root_for_kimura_state_path(&task.path) {
        promote_planned_task_if_active(&repo_root, &mut task)?;
    }
    stamp_or_validate_task_contract_digest(&mut task)?;
    if !task.contract_frozen_at.trim().is_empty() {
        if frozen_contract_snapshot_needs_refresh(&task) {
            write_task_contract_snapshot(&task)?;
        }
        return write_task_runtime_state(&task);
    }
    write_task_contract_snapshot(&task)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::acceptance_types::{AcceptanceItem, AcceptanceKind, AcceptanceStatus};
    use crate::task_types::{CloseoutState, JjBinding, TaskContext, TaskStatus};
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    fn temp_dir(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock drift")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("kimura-{name}-{unique}"));
        fs::create_dir_all(&path).expect("create temp dir");
        path
    }

    fn write_contract_fixture(task: &TaskFile) {
        let dto = TaskFileDto::from(task);
        let rendered = toml::to_string(&dto).expect("serialize task contract");
        if let Some(parent) = task.path.parent() {
            fs::create_dir_all(parent).expect("create task dir");
        }
        fs::write(&task.path, rendered).expect("write task contract");
    }

    // @verifies LIFECYCLE.TASK_CONTRACT.FROZEN_TASKS_PERSIST_RUNTIME_STATE_IN_RUNTIME_SIDECAR
    #[test]
    fn frozen_task_writes_persist_runtime_state_in_sidecar() {
        let repo_root = temp_dir("frozen-task-runtime-sidecar");
        fs::create_dir_all(repo_root.join(".kimura").join("tasks")).expect("tasks dir");
        fs::create_dir_all(repo_root.join(".kimura").join("workspaces")).expect("workspaces dir");
        fs::write(repo_root.join("kimura.toml"), "version = 1\n").expect("repo config");

        let mut task = TaskFile {
            path: repo_root.join(".kimura").join("tasks").join("1.toml"),
            id: "1".to_string(),
            title: "runtime sidecar".to_string(),
            description: "keep contract immutable".to_string(),
            context: TaskContext::default(),
            work: crate::task_types::TaskLaunchConfig::default(),
            review: crate::task_types::TaskLaunchConfig::default(),
            acceptance: vec![AcceptanceItem {
                id: "check".to_string(),
                item_type: AcceptanceKind::Check,
                description: "sample check".to_string(),
                command: "true".to_string(),
                reviewer_profile: String::new(),
                status: AcceptanceStatus::Pending,
            }],
            ..TaskFile::default()
        };
        freeze_task_contract(&mut task).expect("freeze task contract");
        write_contract_fixture(&task);
        task.status = TaskStatus::Accepted;
        task.jj = JjBinding {
            workspace: "task-1".to_string(),
            change_id: "change-123".to_string(),
        };
        task.check.digest = "digest-123".to_string();
        task.closeout = CloseoutState {
            accepted_at: "2026-04-19T00:00:00Z".to_string(),
            notes: "accepted".to_string(),
            ..CloseoutState::default()
        };
        task.acceptance[0].status = AcceptanceStatus::Passed;

        write_task_file(&task).expect("write frozen runtime state");

        let runtime_path = runtime_state_path(&repo_root, "1");
        assert!(runtime_path.is_file(), "missing runtime sidecar");
        let runtime_raw = fs::read_to_string(&runtime_path).expect("read runtime sidecar");
        assert!(runtime_raw.contains("status = \"accepted\""));
        assert!(runtime_raw.contains("workspace = \"task-1\""));
        assert!(runtime_raw.contains("digest = \"digest-123\""));

        let loaded = parse_task_file(&task.path).expect("reload task with runtime overlay");
        assert_eq!(loaded.status, TaskStatus::Accepted);
        assert_eq!(loaded.jj.workspace, "task-1");
        assert_eq!(loaded.jj.change_id, "change-123");
        assert_eq!(loaded.check.digest, "digest-123");
        assert_eq!(loaded.acceptance[0].status, AcceptanceStatus::Passed);
    }

    // @verifies LIFECYCLE.TASK_CONTRACT.FROZEN_TASK_FILES_NORMALIZE_TO_CONTRACT_ONLY_SNAPSHOTS
    #[test]
    fn frozen_task_files_normalize_to_contract_only_snapshots() {
        let repo_root = temp_dir("frozen-task-contract-only");
        fs::create_dir_all(repo_root.join(".kimura").join("tasks")).expect("tasks dir");
        fs::create_dir_all(repo_root.join(".kimura").join("workspaces")).expect("workspaces dir");
        fs::write(repo_root.join("kimura.toml"), "version = 1\n").expect("repo config");

        let mut task = TaskFile {
            path: repo_root.join(".kimura").join("tasks").join("1.toml"),
            id: "1".to_string(),
            title: "contract only".to_string(),
            description: "strip runtime from frozen file".to_string(),
            context: TaskContext::default(),
            work: crate::task_types::TaskLaunchConfig::default(),
            review: crate::task_types::TaskLaunchConfig::default(),
            acceptance: vec![AcceptanceItem {
                id: "review".to_string(),
                item_type: AcceptanceKind::Review,
                description: "review".to_string(),
                command: String::new(),
                reviewer_profile: "maintainer".to_string(),
                status: AcceptanceStatus::Pending,
            }],
            ..TaskFile::default()
        };
        freeze_task_contract(&mut task).expect("freeze task contract");
        write_contract_fixture(&task);

        task.status = TaskStatus::Accepted;
        task.has_forks = true;
        task.jj = JjBinding {
            workspace: "task-1".to_string(),
            change_id: "change-123".to_string(),
        };
        task.check.digest = "digest-123".to_string();
        task.closeout = CloseoutState {
            accepted_at: "2026-04-19T00:00:00Z".to_string(),
            notes: "accepted".to_string(),
            ..CloseoutState::default()
        };
        task.acceptance[0].status = AcceptanceStatus::Passed;

        write_task_file(&task).expect("write normalized frozen task");

        let raw = fs::read_to_string(&task.path).expect("read normalized contract");
        assert!(!raw.contains("status = \"accepted\""));
        assert!(!raw.contains("has_forks = true"));
        assert!(raw.contains("workspace = \"task-1\""));
        assert!(!raw.contains("change_id = \"change-123\""));
        assert!(!raw.contains("digest = \"digest-123\""));
        assert!(!raw.contains("accepted_at = \"2026-04-19T00:00:00Z\""));
        assert!(!raw.contains("notes = \"accepted\""));
        assert!(!raw.contains("status = \"passed\""));
        assert!(raw.contains("contract_frozen_at = "));
        assert!(raw.contains("contract_digest = "));
        assert!(raw.contains("reviewer_profile = \"maintainer\""));
    }

    #[test]
    fn started_task_without_contract_frozen_marker_is_rejected() {
        let repo_root = temp_dir("started-task-missing-freeze-marker");
        fs::create_dir_all(repo_root.join(".kimura").join("tasks")).expect("tasks dir");
        fs::create_dir_all(repo_root.join(".kimura").join("workspaces")).expect("workspaces dir");
        fs::write(repo_root.join("kimura.toml"), "version = 1\n").expect("repo config");

        let mut task = TaskFile {
            path: repo_root.join(".kimura").join("tasks").join("1.toml"),
            id: "1".to_string(),
            title: "started".to_string(),
            description: "missing freeze marker should fail".to_string(),
            context: TaskContext::default(),
            work: crate::task_types::TaskLaunchConfig::default(),
            review: crate::task_types::TaskLaunchConfig::default(),
            ..TaskFile::default()
        };
        freeze_task_contract(&mut task).expect("freeze task contract");
        write_contract_fixture(&task);

        task.contract_frozen_at.clear();
        task.contract_digest.clear();
        task.status = TaskStatus::Active;

        let error = write_task_file(&task).expect_err("started task without freeze marker");
        assert!(format!("{error}").contains("task contract mutated after start: 1"));
    }

    #[test]
    fn frozen_contract_digest_tracks_task_environment_policy() {
        let repo_root = temp_dir("frozen-contract-policy-digest");
        fs::create_dir_all(repo_root.join(".kimura").join("tasks")).expect("tasks dir");
        fs::create_dir_all(repo_root.join(".kimura").join("workspaces")).expect("workspaces dir");
        fs::write(repo_root.join("kimura.toml"), "version = 1\n").expect("repo config");

        let mut task = TaskFile {
            path: repo_root.join(".kimura").join("tasks").join("1.toml"),
            id: "1".to_string(),
            title: "policy".to_string(),
            description: "policy should be frozen".to_string(),
            context: TaskContext::default(),
            work: crate::task_types::TaskLaunchConfig {
                task_environment_policy: "same-machine-work".to_string(),
                ..crate::task_types::TaskLaunchConfig::default()
            },
            review: crate::task_types::TaskLaunchConfig {
                task_environment_policy: "privileged-review".to_string(),
                ..crate::task_types::TaskLaunchConfig::default()
            },
            ..TaskFile::default()
        };
        freeze_task_contract(&mut task).expect("freeze task contract");
        write_contract_fixture(&task);

        task.work.task_environment_policy = "different-work-policy".to_string();
        let error = write_task_file(&task).expect_err("policy mutation should fail");
        assert!(format!("{error}").contains("task contract mutated after start: 1"));
    }

    #[test]
    fn frozen_contract_digest_tracks_prestart_managed_workspace_name() {
        let repo_root = temp_dir("frozen-contract-workspace-name-digest");
        fs::create_dir_all(repo_root.join(".kimura").join("tasks")).expect("tasks dir");
        fs::create_dir_all(repo_root.join(".kimura").join("workspaces")).expect("workspaces dir");
        fs::write(repo_root.join("kimura.toml"), "version = 1\n").expect("repo config");

        let mut task = TaskFile {
            path: repo_root.join(".kimura").join("tasks").join("1.toml"),
            id: "1".to_string(),
            title: "workspace".to_string(),
            description: "workspace name should be frozen".to_string(),
            context: TaskContext::default(),
            work: crate::task_types::TaskLaunchConfig::default(),
            review: crate::task_types::TaskLaunchConfig::default(),
            jj: JjBinding {
                workspace: "review-lane".to_string(),
                ..JjBinding::default()
            },
            ..TaskFile::default()
        };
        freeze_task_contract(&mut task).expect("freeze task contract");
        write_contract_fixture(&task);

        task.jj.workspace = "another-lane".to_string();
        let error = write_task_file(&task).expect_err("workspace mutation should fail");
        assert!(format!("{error}").contains("task contract mutated after start: 1"));
    }

    #[cfg(unix)]
    #[test]
    fn write_task_file_does_not_relax_workspace_binding_permissions() {
        let repo_root = temp_dir("task-store-keeps-workspaces-frozen");
        let tasks_dir = repo_root.join(".kimura").join("tasks");
        let workspaces_dir = repo_root.join(".kimura").join("workspaces");
        fs::create_dir_all(&tasks_dir).expect("tasks dir");
        fs::create_dir_all(&workspaces_dir).expect("workspaces dir");
        fs::write(repo_root.join("kimura.toml"), "version = 1\n").expect("repo config");
        fs::write(workspaces_dir.join(".gitkeep"), "").expect("workspace placeholder");
        fs::set_permissions(&workspaces_dir, fs::Permissions::from_mode(0o555))
            .expect("lock workspaces dir");

        let task = TaskFile {
            path: tasks_dir.join("1.toml"),
            id: "1".to_string(),
            title: "child create friction".to_string(),
            description: "writing task files should not require workspace binding writes"
                .to_string(),
            context: TaskContext::default(),
            work: crate::task_types::TaskLaunchConfig::default(),
            review: crate::task_types::TaskLaunchConfig::default(),
            ..TaskFile::default()
        };

        write_task_file(&task).expect("write task file");

        let mode = fs::metadata(&workspaces_dir)
            .expect("workspace metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o555);
    }
}
