#!/usr/bin/env python3
"""Repo-local Stop hook guard for kimura.

Policy:
- if protected repo files changed and there is no active kimura task or explicit bypass
- fail loudly
- run `jj restore <paths...>` so only protected off-task edits are reverted
"""

from __future__ import annotations

import os
import subprocess
import tomllib
from pathlib import Path

CHANGE_PREFIXES = ("A ", "M ", "D ", "R ", "C ", "? ")


def find_repo_root(start: Path) -> Path | None:
    current = start.resolve()
    for candidate in (current, *current.parents):
        if (candidate / ".kimura.toml").exists():
            return candidate
    return None


def current_workspace_name() -> str:
    env_workspace = os.environ.get("KIMURA_WORKSPACE_NAME")
    if env_workspace:
        return env_workspace

    try:
        result = subprocess.run(
            ["jj", "workspace", "list"],
            check=True,
            capture_output=True,
            text=True,
        )
    except (FileNotFoundError, subprocess.CalledProcessError):
        return "default"

    lines = [line.strip() for line in result.stdout.splitlines() if line.strip()]
    if len(lines) == 1:
        name, _, _rest = lines[0].partition(":")
        if name:
            return name.strip()

    return "default"


def read_workspace_task_id(path: Path) -> str:
    if not path.exists():
        return ""
    try:
        data = tomllib.loads(path.read_text())
    except (OSError, tomllib.TOMLDecodeError):
        return ""
    value = data.get("task_id", "")
    return value.strip() if isinstance(value, str) else ""


def jj_available(repo_root: Path) -> bool:
    try:
        result = subprocess.run(
            ["jj", "root"],
            cwd=repo_root,
            check=True,
            capture_output=True,
            text=True,
        )
    except (FileNotFoundError, subprocess.CalledProcessError):
        return False
    return result.stdout.strip() != ""


def normalize_scope_entry(value: str) -> str:
    normalized = value.strip().replace("\\", "/")
    while normalized.startswith("./"):
        normalized = normalized[2:]
    return normalized


def load_enforcement_scope(repo_root: Path) -> tuple[list[str], list[str]]:
    config_path = repo_root / ".kimura.toml"
    if not config_path.exists():
        return [], []

    try:
        data = tomllib.loads(config_path.read_text())
    except (OSError, tomllib.TOMLDecodeError):
        return [], []

    enforcement = data.get("enforcement", {})
    if not isinstance(enforcement, dict):
        return [], []

    protected_paths = enforcement.get("protected_paths", [])
    ignored_paths = enforcement.get("ignored_paths", [])

    protected = [
        normalize_scope_entry(value)
        for value in protected_paths
        if isinstance(value, str) and value.strip()
    ]
    ignored = [
        normalize_scope_entry(value)
        for value in ignored_paths
        if isinstance(value, str) and value.strip()
    ]
    return protected, ignored


def parse_changed_paths(repo_root: Path) -> list[str]:
    try:
        result = subprocess.run(
            ["jj", "status"],
            cwd=repo_root,
            check=True,
            capture_output=True,
            text=True,
        )
    except (FileNotFoundError, subprocess.CalledProcessError):
        return []

    changed_paths: list[str] = []
    for raw_line in result.stdout.splitlines():
        line = raw_line.rstrip()
        if not line:
            continue
        if not any(line.startswith(prefix) for prefix in CHANGE_PREFIXES):
            continue

        path = normalize_scope_entry(line[2:].strip())
        if path:
            changed_paths.append(path)

    return changed_paths


def path_matches_scope(path: str, scope: str) -> bool:
    if not scope:
        return True

    if scope.endswith("/"):
        return path.startswith(scope)

    return path == scope or path.startswith(f"{scope}/")


def path_is_ignored(path: str, ignored_paths: list[str]) -> bool:
    return any(path_matches_scope(path, scope) for scope in ignored_paths)


def path_is_protected(path: str, protected_paths: list[str]) -> bool:
    if not protected_paths:
        return False
    return any(path_matches_scope(path, scope) for scope in protected_paths)


def protected_changed_paths(repo_root: Path) -> list[str]:
    protected_paths, ignored_paths = load_enforcement_scope(repo_root)
    changed_paths = parse_changed_paths(repo_root)

    return [
        path
        for path in changed_paths
        if not path_is_ignored(path, ignored_paths)
        and path_is_protected(path, protected_paths)
    ]


def restore_paths(repo_root: Path, paths: list[str]) -> bool:
    if not paths:
        return True

    try:
        subprocess.run(
            ["jj", "restore", *paths],
            cwd=repo_root,
            check=True,
            capture_output=True,
            text=True,
        )
    except (FileNotFoundError, subprocess.CalledProcessError):
        return False
    return True


def main() -> int:
    repo_root = find_repo_root(Path.cwd())
    if repo_root is None:
        return 0

    if os.environ.get("KIMURA_BYPASS"):
        return 0

    if not jj_available(repo_root):
        return 0

    changed_paths = protected_changed_paths(repo_root)
    if not changed_paths:
        return 0

    workspace_name = current_workspace_name()
    workspace_path = repo_root / ".kimura" / "workspaces" / f"{workspace_name}.toml"
    if read_workspace_task_id(workspace_path):
        return 0

    restored = restore_paths(repo_root, changed_paths)
    if restored:
        print(
            "kimura stop guard: protected repo edits were made outside an active kimura task; "
            "protected changes were reverted with `jj restore <paths...>`.",
        )
    else:
        print(
            "kimura stop guard: protected repo edits were made outside an active kimura task; "
            "attempted `jj restore <paths...>`, but restore failed.",
        )
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
