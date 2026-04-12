#!/usr/bin/env python3
"""Launch and manage an interactive remote Codex rehearsal harness for kimura.

Phase 1 scope:
- start a real `codex app-server --listen ...` process
- persist a small local session record under `.tmp/`
- print the exact interactive `codex --remote ...` command to run
- report status and stop the server cleanly

This is the authoritative rehearsal substrate for turn-bound `Stop` hook checks.
It intentionally does not treat `codex exec` as an equivalent test path.
"""

from __future__ import annotations

import argparse
import json
import os
import signal
import socket
import subprocess
import sys
import time
from dataclasses import asdict, dataclass
from datetime import UTC, datetime
from pathlib import Path
from urllib.parse import urlparse
from uuid import uuid4


def now_iso() -> str:
    return datetime.now(UTC).isoformat().replace("+00:00", "Z")


def runtime_root(repo_root: Path) -> Path:
    return repo_root / ".tmp" / "kimura-remote-harness"


def sessions_root(repo_root: Path) -> Path:
    path = runtime_root(repo_root) / "sessions"
    path.mkdir(parents=True, exist_ok=True)
    return path


def logs_root(repo_root: Path) -> Path:
    path = runtime_root(repo_root) / "logs"
    path.mkdir(parents=True, exist_ok=True)
    return path


def infer_repo_root(start: Path) -> Path:
    current = start.resolve()
    for candidate in (current, *current.parents):
        if (candidate / ".kimura.toml").exists():
            return candidate
    return current


def infer_session_id() -> str:
    return f"kimura-remote-{uuid4().hex[:10]}"


def parse_listen_url(url: str) -> tuple[str, int]:
    parsed = urlparse(url)
    if parsed.scheme != "ws":
        raise ValueError(f"expected ws:// URL, got {url!r}")
    if parsed.hostname is None or parsed.port is None:
        raise ValueError(f"listen URL must include hostname and port, got {url!r}")
    return parsed.hostname, parsed.port


def wait_for_listener(host: str, port: int, timeout_seconds: float) -> None:
    deadline = time.monotonic() + timeout_seconds
    while time.monotonic() < deadline:
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
            sock.settimeout(0.2)
            if sock.connect_ex((host, port)) == 0:
                return
        time.sleep(0.05)
    raise TimeoutError(f"listener on {host}:{port} did not become ready within {timeout_seconds:.1f}s")


def pid_is_alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
    except OSError:
        return False
    return True


@dataclass
class SessionRecord:
    session_id: str
    repo_root: str
    listen_url: str
    codex_bin: str
    app_server_pid: int
    log_path: str
    started_at: str
    stopped_at: str | None = None

    @property
    def remote_command(self) -> str:
        return (
            f"codex --enable codex_hooks --remote {self.listen_url} "
            f"-C {shell_quote(self.repo_root)}"
        )


def shell_quote(value: str) -> str:
    if value.isalnum() or all(ch.isalnum() or ch in "/._-:" for ch in value):
        return value
    return "'" + value.replace("'", "'\"'\"'") + "'"


def session_path(repo_root: Path, session_id: str) -> Path:
    return sessions_root(repo_root) / f"{session_id}.json"


def load_session(repo_root: Path, session_id: str) -> SessionRecord:
    path = session_path(repo_root, session_id)
    payload = json.loads(path.read_text())
    return SessionRecord(**payload)


def save_session(repo_root: Path, record: SessionRecord) -> None:
    path = session_path(repo_root, record.session_id)
    path.write_text(json.dumps(asdict(record), indent=2) + "\n")


def start_session(repo_root: Path, args: argparse.Namespace) -> int:
    session_id = args.session or infer_session_id()
    path = session_path(repo_root, session_id)
    if path.exists():
        print(f"session already exists: {path}", file=sys.stderr)
        return 1

    host, port = parse_listen_url(args.listen)
    log_path = logs_root(repo_root) / f"{session_id}.log"
    with log_path.open("w") as log_file:
        process = subprocess.Popen(
            [args.codex_bin, "app-server", "--listen", args.listen],
            cwd=repo_root,
            stdin=subprocess.DEVNULL,
            stdout=log_file,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )

    try:
        wait_for_listener(host, port, args.startup_timeout)
    except Exception:
        process.terminate()
        try:
            process.wait(timeout=2)
        except subprocess.TimeoutExpired:
            process.kill()
        raise

    record = SessionRecord(
        session_id=session_id,
        repo_root=str(repo_root),
        listen_url=args.listen,
        codex_bin=args.codex_bin,
        app_server_pid=process.pid,
        log_path=str(log_path),
        started_at=now_iso(),
    )
    save_session(repo_root, record)

    print(f"session: {record.session_id}")
    print(f"repo:    {record.repo_root}")
    print(f"listen:  {record.listen_url}")
    print(f"pid:     {record.app_server_pid}")
    print(f"log:     {record.log_path}")
    print("remote:")
    print(f"  {record.remote_command}")
    print("next:")
    print("  1. run the remote command above in a separate terminal")
    print("  2. attempt a protected off-task edit and let the turn end")
    print("  3. inspect the repo diff and harness status after the stop hook runs")
    return 0


def status_session(repo_root: Path, args: argparse.Namespace) -> int:
    if args.session:
        records = [load_session(repo_root, args.session)]
    else:
        records = [
            load_session(repo_root, path.stem)
            for path in sorted(sessions_root(repo_root).glob("*.json"))
        ]

    if not records:
        print("no remote harness sessions recorded")
        return 0

    for record in records:
        state = "alive" if pid_is_alive(record.app_server_pid) else "dead"
        print(f"session: {record.session_id}")
        print(f"repo:    {record.repo_root}")
        print(f"listen:  {record.listen_url}")
        print(f"pid:     {record.app_server_pid} ({state})")
        print(f"log:     {record.log_path}")
        print(f"started: {record.started_at}")
        if record.stopped_at:
            print(f"stopped: {record.stopped_at}")
        print(f"remote:  {record.remote_command}")
        print()
    return 0


def stop_session(repo_root: Path, args: argparse.Namespace) -> int:
    if not args.session:
        print("--session is required for stop", file=sys.stderr)
        return 1

    record = load_session(repo_root, args.session)
    if pid_is_alive(record.app_server_pid):
        os.kill(record.app_server_pid, signal.SIGTERM)
        deadline = time.monotonic() + 5.0
        while time.monotonic() < deadline:
            if not pid_is_alive(record.app_server_pid):
                break
            time.sleep(0.05)
        else:
            os.kill(record.app_server_pid, signal.SIGKILL)

    record.stopped_at = now_iso()
    save_session(repo_root, record)
    print(f"stopped session {record.session_id}")
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Manage the interactive remote Codex harness used for kimura stop-hook rehearsal.",
    )
    parser.add_argument(
        "--repo",
        default=".",
        help="repo root or any path inside the target kimura repo",
    )

    subparsers = parser.add_subparsers(dest="command", required=True)

    start = subparsers.add_parser("start", help="start a remote Codex app-server harness")
    start.add_argument("--session", help="explicit session id")
    start.add_argument(
        "--listen",
        default="ws://127.0.0.1:8787",
        help="websocket listen URL for `codex app-server`",
    )
    start.add_argument(
        "--codex-bin",
        default="codex",
        help="Codex CLI binary to launch",
    )
    start.add_argument(
        "--startup-timeout",
        type=float,
        default=10.0,
        help="seconds to wait for the app-server listener",
    )

    status = subparsers.add_parser("status", help="show harness session status")
    status.add_argument("--session", help="show only one recorded session")

    stop = subparsers.add_parser("stop", help="stop a running harness session")
    stop.add_argument("--session", required=True, help="session id to stop")

    return parser


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()
    repo_root = infer_repo_root(Path(args.repo))

    if args.command == "start":
        return start_session(repo_root, args)
    if args.command == "status":
        return status_session(repo_root, args)
    if args.command == "stop":
        return stop_session(repo_root, args)

    parser.error(f"unknown command: {args.command}")
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
