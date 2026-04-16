/**
@module KIMURA.TESTS.SUPPORT.PORTS
Provides narrow production-owned ports that let integration tests inspect or rewrite durable task files through the real substrate serialization and contract-digest path instead of reimplementing that logic in the harness.
*/
// @fileimplements KIMURA.TESTS.SUPPORT.PORTS
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::KimuraError;
use crate::task_ids::archived_tasks_dir;
use crate::task_store::{find_task_path_by_id, parse_task_file, resolve_task_path};
use crate::task_store::{freeze_task_contract, write_task_file};
use crate::wire::TaskFileDto;
use crate::workflow_authority::privileged_workflow_authority_env_under;
use crate::workspace_control_plane::clear_repo_control_plane_permission_friction;

fn task_path(repo_root: &Path, task_id: &str) -> PathBuf {
    resolve_task_path(repo_root, task_id)
        .unwrap_or_else(|err| panic!("failed to resolve task {task_id}: {err}"))
}

fn archived_task_path(repo_root: &Path, task_id: &str) -> PathBuf {
    let tasks_dir = repo_root.join(".kimura").join("tasks");
    let archive_dir = archived_tasks_dir(&tasks_dir);
    find_task_path_by_id(&archive_dir, task_id)
        .unwrap_or_else(|err| panic!("failed to resolve archived task {task_id}: {err}"))
}

pub fn read_task_toml(repo_root: &Path, task_id: &str) -> toml::Value {
    let path = task_path(repo_root, task_id);
    let task = parse_task_file(&path)
        .unwrap_or_else(|err| panic!("failed to load task {}: {err}", path.display()));
    toml::Value::try_from(TaskFileDto::from(&task))
        .unwrap_or_else(|err| panic!("failed to render task {}: {err}", path.display()))
}

pub fn read_archived_task_toml(repo_root: &Path, task_id: &str) -> toml::Value {
    let path = archived_task_path(repo_root, task_id);
    let task = parse_task_file(&path)
        .unwrap_or_else(|err| panic!("failed to load archived task {}: {err}", path.display()));
    toml::Value::try_from(TaskFileDto::from(&task))
        .unwrap_or_else(|err| panic!("failed to render archived task {}: {err}", path.display()))
}

pub fn write_task_toml(repo_root: &Path, task_id: &str, value: &toml::Value) {
    let path = task_path(repo_root, task_id);
    let dto = toml::from_str::<TaskFileDto>(&value.to_string()).unwrap_or_else(|source| {
        panic!(
            "{}",
            KimuraError::TomlParse {
                path: path.clone(),
                source,
            }
        )
    });
    let mut task = dto.into_domain(path);
    if !task.contract_frozen_at.trim().is_empty() {
        freeze_task_contract(&mut task)
            .unwrap_or_else(|err| panic!("failed to freeze task contract {}: {err}", task_id));
        clear_repo_control_plane_permission_friction(repo_root).unwrap_or_else(|err| {
            panic!(
                "failed to clear repo control plane friction for {}: {err}",
                task_id
            )
        });
        let rendered = toml::to_string(&TaskFileDto::from(&task))
            .unwrap_or_else(|err| panic!("failed to serialize task file {}: {err}", task_id));
        fs::write(&task.path, rendered)
            .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", task_id));
        let runtime_path = repo_root
            .join(".kimura")
            .join("runtime")
            .join("tasks")
            .join(format!("{task_id}.toml"));
        let _ = fs::remove_file(runtime_path);
    } else {
        task.contract_digest.clear();
        write_task_file(&task)
            .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", task_id));
    }
}

pub fn signed_privileged_workflow_authority_env(
    state_root: &Path,
    repo_root: &Path,
    workspace_name: &str,
    workspace_root: &Path,
    task_id: &str,
    session_id: &str,
) -> Vec<(String, String)> {
    privileged_workflow_authority_env_under(
        state_root,
        repo_root,
        workspace_name,
        workspace_root,
        task_id,
        session_id,
    )
    .unwrap_or_else(|err| panic!("failed to sign privileged workflow authority env: {err}"))
}
