#!/usr/bin/env python3
"""Minimal tjj command scaffold.

Current MVP:
 - tjj task create <slug> [--title <title>]
- tjj task start <task-id>
- tjj task status

This version reads `.tjj.toml`, binds an existing task to the current
workspace, emits an execution brief, and uses the current jj workspace when it
can resolve it safely.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import tomllib
from pathlib import Path


def find_repo_root(start: Path) -> Path:
    current = start.resolve()
    for candidate in (current, *current.parents):
        if (candidate / ".tjj.toml").exists():
            return candidate
    raise SystemExit("tjj: could not find repo root containing .tjj.toml")


def load_repo_config(repo_root: Path) -> dict:
    with (repo_root / ".tjj.toml").open("rb") as handle:
        return tomllib.load(handle)


def normalize_slug(value: str) -> str:
    slug = re.sub(r"[^a-z0-9]+", "-", value.strip().lower()).strip("-")
    if not slug:
        raise SystemExit("tjj: task slug must include at least one letter or digit")
    return slug


def next_task_id(tasks_dir: Path, id_prefix: str, id_width: int) -> str:
    existing = sorted(tasks_dir.glob(f"{id_prefix}-*.toml"))
    if not existing:
        return f"{id_prefix}-{1:0{id_width}d}"
    highest = 0
    for path in existing:
        match = re.match(rf"^({re.escape(id_prefix)})-(\d+)", path.stem)
        if match:
            highest = max(highest, int(match.group(2)))
    return f"{id_prefix}-{highest + 1:0{id_width}d}"

def current_workspace_name() -> str:
    env_workspace = subprocess.os.environ.get("TJJ_WORKSPACE_NAME")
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


def workspace_state_path(repo_root: Path, workspace_name: str) -> Path:
    return repo_root / ".tjj" / "workspaces" / f"{workspace_name}.toml"


def read_workspace_task_id(path: Path) -> str:
    if not path.exists():
        return ""
    for line in path.read_text().splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if "=" not in line:
            continue
        key, value = line.split("=", 1)
        if key.strip() == "task_id":
            return value.strip().strip('"')
    return ""


def write_workspace_task_id(path: Path, task_id: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(f'task_id = "{task_id}"\n')


def render_execution_brief(task_path: Path, task: dict) -> str:
    lines = [
        "Execution brief",
        f'Task: {task.get("id", "")} {task.get("title", "")}'.rstrip(),
        f'Status: {task.get("status", "")}',
        f"Task file: {task_path}",
        f'Workspace: {task.get("jj", {}).get("workspace", "")}',
    ]
    change_id = task.get("jj", {}).get("change_id", "")
    bookmark = task.get("jj", {}).get("bookmark", "")
    if change_id:
        lines.append(f"Change: {change_id}")
    if bookmark:
        lines.append(f"Bookmark: {bookmark}")
    lines.extend(["", "Description:"])
    description = task.get("description", "")
    lines.append(f"- {description}" if description else "- (none)")
    lines.append("Planned work:")
    planned = task.get("planned_work", [])
    if planned:
        lines.extend(f"- {item}" for item in planned)
    else:
        lines.append("- (none)")
    lines.append("Context refs:")
    refs = task.get("context", {}).get("refs", [])
    if refs:
        lines.extend(f"- {item}" for item in refs)
    else:
        lines.append("- (none)")
    lines.append("Context guidance:")
    guidance = task.get("context", {}).get("guidance", [])
    if guidance:
        lines.extend(f"- {item}" for item in guidance)
    else:
        lines.append("- (none)")
    lines.append("Acceptance:")
    acceptance = task.get("acceptance", [])
    if acceptance:
        for item in acceptance:
            detail = ""
            if item.get("command"):
                detail = f' command={item["command"]}'
            elif item.get("auditor_profile"):
                detail = f' auditor={item["auditor_profile"]}'
            lines.append(
                f'- [{item.get("type", "")}] {item.get("id", "")}: {item.get("description", "")}{detail} status={item.get("status", "")}'
            )
    else:
        lines.append("- (none)")
    return "\n".join(lines)


def find_task_path(tasks_dir: Path, task_id: str) -> Path:
    matches = sorted(tasks_dir.glob(f"{task_id}-*.toml"))
    if not matches:
        raise SystemExit(f"tjj: task file not found for id: {task_id}")
    if len(matches) > 1:
        raise SystemExit(f"tjj: multiple task files found for id: {task_id}")
    return matches[0]


def title_from_slug(slug: str) -> str:
    return slug.replace("-", " ").title()


def cmd_task_create(args: argparse.Namespace) -> int:
    repo_root = find_repo_root(Path.cwd())
    config = load_repo_config(repo_root)
    tasks_dir = repo_root / config["tasks"]["directory"]
    tasks_dir.mkdir(parents=True, exist_ok=True)

    slug = normalize_slug(args.slug)
    title = args.title or title_from_slug(slug)
    task_id = next_task_id(
        tasks_dir,
        config["tasks"]["id_prefix"],
        int(config["tasks"]["id_width"]),
    )
    task_path = tasks_dir / f"{task_id}-{slug}.toml"

    task = {
        "id": task_id,
        "slug": slug,
        "title": title,
        "status": "planned",
        "description": "",
        "planned_work": [],
        "context": {
            "refs": config.get("defaults", {}).get("canonical_refs", []),
            "guidance": [],
        },
        "jj": {
            "change_id": "",
            "workspace": "",
            "bookmark": "",
        },
        "acceptance": [
            {
                "id": item["id"],
                "type": "programmatic",
                "description": item["description"],
                "command": item["command"],
                "status": "pending",
            }
            for item in config.get("defaults", {}).get("programmatic", [])
        ],
        "closeout": {
            "closed_at": "",
            "landed": False,
            "notes": "",
        },
    }
    task_path.write_text(_render_task_toml(task))

    print(f"Created task {task_id}: {title}")
    print(task_path)
    return 0


def cmd_task_start(args: argparse.Namespace) -> int:
    repo_root = find_repo_root(Path.cwd())
    config = load_repo_config(repo_root)
    tasks_dir = repo_root / config["tasks"]["directory"]
    workspace_name = current_workspace_name()
    task_path = find_task_path(tasks_dir, args.task_id)
    task = tomllib.loads(task_path.read_text())
    task.setdefault("jj", {})
    task["jj"]["workspace"] = workspace_name
    task_path.write_text(_render_task_toml(task))
    write_workspace_task_id(workspace_state_path(repo_root, workspace_name), args.task_id)

    print(f"Started task {args.task_id} in workspace {workspace_name}")
    print()
    print(render_execution_brief(task_path, task))
    return 0


def cmd_task_status(_: argparse.Namespace) -> int:
    repo_root = find_repo_root(Path.cwd())
    config = load_repo_config(repo_root)
    workspace_name = current_workspace_name()
    active_task = read_workspace_task_id(workspace_state_path(repo_root, workspace_name))
    if not active_task:
        print(f"No active tjj task for workspace: {workspace_name}")
        return 0

    tasks_dir = repo_root / config["tasks"]["directory"]
    matches = sorted(tasks_dir.glob(f"{active_task}-*.toml"))
    if not matches:
        print(f"Workspace task id set but task file missing: {active_task}")
        return 1

    print(f"Workspace: {workspace_name}")
    print(f"Active task: {active_task}")
    print(matches[0])
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="tjj")
    subparsers = parser.add_subparsers(dest="command", required=True)

    task_parser = subparsers.add_parser("task")
    task_subparsers = task_parser.add_subparsers(dest="task_command", required=True)

    create_parser = task_subparsers.add_parser("create")
    create_parser.add_argument("slug")
    create_parser.add_argument("--title")
    create_parser.set_defaults(func=cmd_task_create)

    start_parser = task_subparsers.add_parser("start")
    start_parser.add_argument("task_id")
    start_parser.set_defaults(func=cmd_task_start)

    status_parser = task_subparsers.add_parser("status")
    status_parser.set_defaults(func=cmd_task_status)

    return parser


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())


def _render_toml_string_list(values: list[str]) -> str:
    escaped = [value.replace("\\", "\\\\").replace('"', '\\"') for value in values]
    return "[" + ", ".join(f'"{value}"' for value in escaped) + "]"


def _render_task_toml(task: dict) -> str:
    context = task.get("context", {})
    jj = task.get("jj", {})
    acceptance = task.get("acceptance", [])
    lines = [
        "version = 1",
        f'id = "{task.get("id", "")}"',
        f'slug = "{task.get("slug", "")}"',
        f'title = "{str(task.get("title", "")).replace(chr(34), r"\"")}"',
        f'status = "{task.get("status", "")}"',
        f'description = "{str(task.get("description", "")).replace(chr(34), r"\"")}"',
        "",
        f'planned_work = {_render_toml_string_list(task.get("planned_work", []))}',
        "",
        "[context]",
        f'refs = {_render_toml_string_list(context.get("refs", []))}',
        f'guidance = {_render_toml_string_list(context.get("guidance", []))}',
        "",
        "[jj]",
        f'change_id = "{jj.get("change_id", "")}"',
        f'workspace = "{jj.get("workspace", "")}"',
        f'bookmark = "{jj.get("bookmark", "")}"',
        "",
    ]
    for item in acceptance:
        lines.extend(
            [
                "[[acceptance]]",
                f'id = "{item.get("id", "")}"',
                f'type = "{item.get("type", "")}"',
                f'description = "{str(item.get("description", "")).replace(chr(34), r"\"")}"',
            ]
        )
        if item.get("command"):
            lines.append(f'command = "{str(item["command"]).replace(chr(34), r"\"")}"')
        if item.get("auditor_profile"):
            lines.append(
                f'auditor_profile = "{str(item["auditor_profile"]).replace(chr(34), r"\"")}"'
            )
        lines.extend([f'status = "{item.get("status", "")}"', ""])
    closeout = task.get("closeout", {})
    lines.extend(
        [
            "[closeout]",
            f'closed_at = "{closeout.get("closed_at", "")}"',
            f'landed = {"true" if closeout.get("landed", False) else "false"}',
            f'notes = "{str(closeout.get("notes", "")).replace(chr(34), r"\"")}"',
            "",
        ]
    )
    return "\n".join(lines)
