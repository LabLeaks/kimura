/**
@module KIMURA.TESTS.SUPPORT.PORTS
Provides narrow production-owned ports that let integration tests inspect or rewrite durable task files through the real substrate serialization and contract-digest path instead of reimplementing that logic in the harness.
*/
// @fileimplements KIMURA.TESTS.SUPPORT.PORTS
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::KimuraError;
use crate::task_ids::archived_tasks_dir;
use crate::task_store::{find_task_path_by_id, resolve_task_path, write_task_file};
use crate::wire::TaskFileDto;

fn read_toml_value(path: &Path) -> toml::Value {
    let raw = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read task file {}: {err}", path.display()));
    raw.parse::<toml::Value>()
        .unwrap_or_else(|err| panic!("failed to parse task file {}: {err}", path.display()))
}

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
    read_toml_value(&task_path(repo_root, task_id))
}

pub fn read_archived_task_toml(repo_root: &Path, task_id: &str) -> toml::Value {
    read_toml_value(&archived_task_path(repo_root, task_id))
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
    task.contract_digest.clear();
    write_task_file(&task)
        .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", task_id));
}
