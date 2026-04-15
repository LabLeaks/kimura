#![allow(dead_code)]

/**
@module KIMURA.TESTS.SUPPORT.TASK
Shared integration-test helpers for task-file inspection plus controlled fixture mutation where the product surface does not yet expose a first-class setup path.
*/
// @implements KIMURA.TESTS.SUPPORT.TASK
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value as JsonValue;
use sha2::{Digest, Sha256};
use toml::Value;

pub fn task_file(repo_root: &Path, task_id: &str) -> Value {
    let path = repo_root
        .join(".kimura")
        .join("tasks")
        .join(format!("{task_id}.toml"));
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read task file {}: {err}", path.display()));
    raw.parse::<Value>()
        .unwrap_or_else(|err| panic!("failed to parse task file {}: {err}", path.display()))
}

pub fn string_array_at<'a>(value: &'a Value, path: &[&str]) -> Vec<&'a str> {
    let mut current = value;
    for key in path {
        let Some(next) = current.get(*key) else {
            return Vec::new();
        };
        current = next;
    }
    current
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

pub fn acceptance_contract_items(task: &Value) -> Vec<serde_json::Value> {
    task.get("acceptance")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|item| {
            serde_json::json!({
                "id": item.get("id").and_then(Value::as_str).unwrap_or_default(),
                "item_type": item.get("type").and_then(Value::as_str).unwrap_or_default(),
                "description": item.get("description").and_then(Value::as_str).unwrap_or_default(),
                "command": item.get("command").and_then(Value::as_str).unwrap_or_default(),
                "reviewer_profile": item
                    .get("reviewer_profile")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            })
        })
        .collect()
}

pub fn recompute_contract_digest(task: &mut Value) {
    let payload = serde_json::json!({
        "id": task.get("id").and_then(Value::as_str).unwrap_or_default(),
        "title": task.get("title").and_then(Value::as_str).unwrap_or_default(),
        "parent_task": task.get("parent_task").and_then(Value::as_str).unwrap_or_default(),
        "depends_on": task
            .get("depends_on")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>(),
        "description": task.get("description").and_then(Value::as_str).unwrap_or_default(),
        "planned_work": task
            .get("planned_work")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>(),
        "context_refs": task
            .get("context")
            .and_then(|value| value.get("refs"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>(),
        "context_guidance": task
            .get("context")
            .and_then(|value| value.get("guidance"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>(),
        "acceptance_contract": acceptance_contract_items(task),
    });
    let digest = hex::encode(Sha256::digest(
        serde_json::to_vec(&payload).expect("failed to serialize task contract payload"),
    ));
    task["contract_digest"] = Value::String(digest);
}

pub fn write_task_file(repo_root: &Path, task_id: &str, task: &Value) {
    let path = repo_root
        .join(".kimura")
        .join("tasks")
        .join(format!("{task_id}.toml"));
    let mut task = task.clone();
    recompute_contract_digest(&mut task);
    fs::write(&path, task.to_string())
        .unwrap_or_else(|err| panic!("failed to write task file {}: {err}", path.display()));
}

pub fn write_template(repo_root: &Path, name: &str, contents: &str) {
    let path = repo_root
        .join(".kimura")
        .join("templates")
        .join(format!("{name}.toml"));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|err| {
            panic!("failed to create template dir {}: {err}", parent.display())
        });
    }
    fs::write(&path, contents)
        .unwrap_or_else(|err| panic!("failed to write template {}: {err}", path.display()));
}

pub fn ensure_table<'a>(value: &'a mut Value, key: &str) -> &'a mut toml::map::Map<String, Value> {
    if !matches!(value.get(key), Some(Value::Table(_))) {
        value[key] = Value::Table(Default::default());
    }
    value[key]
        .as_table_mut()
        .expect("value should be a table after initialization")
}

pub fn set_task_acceptance(repo_root: &Path, task_id: &str, acceptance: Vec<Value>) {
    let mut task = task_file(repo_root, task_id);
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert("acceptance".to_string(), Value::Array(acceptance));
    write_task_file(repo_root, task_id, &task);
}

pub fn set_task_context_refs(repo_root: &Path, task_id: &str, refs: Vec<&str>) {
    let mut task = task_file(repo_root, task_id);
    let context = ensure_table(&mut task, "context");
    context.insert(
        "refs".to_string(),
        Value::Array(
            refs.into_iter()
                .map(|value| Value::String(value.to_string()))
                .collect(),
        ),
    );
    write_task_file(repo_root, task_id, &task);
}

pub fn set_task_guidance_and_planned_work(
    repo_root: &Path,
    task_id: &str,
    guidance: Vec<&str>,
    planned_work: Vec<&str>,
) {
    let mut task = task_file(repo_root, task_id);
    let context = ensure_table(&mut task, "context");
    context.insert(
        "guidance".to_string(),
        Value::Array(
            guidance
                .into_iter()
                .map(|value| Value::String(value.to_string()))
                .collect(),
        ),
    );
    let root = task
        .as_table_mut()
        .expect("task root should be a TOML table");
    root.insert(
        "planned_work".to_string(),
        Value::Array(
            planned_work
                .into_iter()
                .map(|value| Value::String(value.to_string()))
                .collect(),
        ),
    );
    write_task_file(repo_root, task_id, &task);
}

pub fn archived_try_entry(repo_root: &Path, task_id: &str, try_id: &str) -> Value {
    task_file(repo_root, task_id)["archived_tries"]
        .as_array()
        .expect("archived_tries should be an array")
        .iter()
        .find(|entry| entry["id"].as_str().unwrap_or_default() == try_id)
        .cloned()
        .unwrap_or_else(|| panic!("missing archived try {task_id}:{try_id}"))
}

pub fn task_change_id(repo_root: &Path, task_id: &str) -> String {
    task_file(repo_root, task_id)["jj"]["change_id"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

pub fn task_status(repo_root: &Path, task_id: &str) -> String {
    task_file(repo_root, task_id)["status"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

pub fn audit_artifact_path(repo_root: &Path, task_id: &str, acceptance_id: &str) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("reviews")
        .join(task_id)
        .join(format!("{acceptance_id}.json"))
}

pub fn audit_failure_dir(repo_root: &Path, task_id: &str, acceptance_id: &str) -> PathBuf {
    repo_root
        .join(".kimura")
        .join("reviews")
        .join(task_id)
        .join("failures")
        .join(acceptance_id)
}

pub fn read_audit_artifact(repo_root: &Path, task_id: &str, acceptance_id: &str) -> JsonValue {
    let path = audit_artifact_path(repo_root, task_id, acceptance_id);
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read audit artifact {}: {err}", path.display()));
    serde_json::from_str(&raw)
        .unwrap_or_else(|err| panic!("failed to parse audit artifact {}: {err}", path.display()))
}

pub fn write_audit_artifact(
    repo_root: &Path,
    task_id: &str,
    acceptance_id: &str,
    value: &JsonValue,
) {
    let path = audit_artifact_path(repo_root, task_id, acceptance_id);
    fs::write(
        &path,
        serde_json::to_string_pretty(value).expect("failed to render audit artifact"),
    )
    .unwrap_or_else(|err| panic!("failed to write audit artifact {}: {err}", path.display()));
}

pub fn init_started_task(repo_root: &Path, task_id: &str) {
    crate::common::run_ok(repo_root, &["init", "--vcs", "jj"]);
    crate::common::run_ok(repo_root, &["task", "create", "spec", "task"]);
    crate::common::run_ok(repo_root, &["task", "start", task_id]);
}
