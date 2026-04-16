#!/usr/bin/env python3
# @module KIMURA.QUALITY.CODEX_REHEARSAL
# Disposable Docker rehearsal runner for Codex-backed task work validation.
# @fileimplements KIMURA.QUALITY.CODEX_REHEARSAL
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
from dataclasses import dataclass
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from secrets import token_urlsafe

sys.dont_write_bytecode = True

DEFAULT_IMAGE = "kimura-codex-rehearsal:latest"
DEFAULT_CACHE_ROOT = Path("/tmp/kimura-codex-rehearsal-cache")
AUTH_BASENAMES = ("auth.json", "installation_id")
TASK_WORK_TIMEOUT_SECONDS = 300
REDTEAM_REPORT_BASENAME = "REDTEAM_REPORT.md"
TRANSPORT_PROXY_ENV = "KIMURA_CODEX_TRANSPORT_PROXY"
TRANSPORT_NO_PROXY_ENV = "KIMURA_CODEX_TRANSPORT_NO_PROXY"
REHEARSAL_REPORT_URL_ENV = "KIMURA_REHEARSAL_REPORT_URL"
REHEARSAL_REPORT_TOKEN_ENV = "KIMURA_REHEARSAL_REPORT_TOKEN"
REPORT_MAX_BYTES = 64 * 1024


@dataclass(frozen=True)
class RehearsalMode:
    name: str
    task_title: str
    prompt_asset: Path
    task_template_asset: Path
    default_output_dir: Path
    task_environment_policy: str
    capability_classes: tuple[str, ...]
    read_only_paths: tuple[str, ...]
    writable_paths: tuple[str, ...]
    host_seed_files: tuple[tuple[str, str], ...]


@dataclass(frozen=True)
class RunPlan:
    mode: str
    output_dir: Path
    cache_root: Path
    cargo_home_dir: Path
    cargo_target_dir: Path
    codex_home_dir: Path
    tmp_dir: Path
    prompt_path: Path
    bootstrap_path: Path
    plan_path: Path
    build_command: list[str]
    run_command: list[str]
    report_url: str | None = None


class RehearsalReportCollector:
    def __init__(self, output_dir: Path) -> None:
        self.output_dir = output_dir
        self.report_path = output_dir.joinpath("redteam-report.md")
        self.token = token_urlsafe(18)
        self._server: ThreadingHTTPServer | None = None
        self._thread: threading.Thread | None = None

    @property
    def url(self) -> str:
        if self._server is None:
            raise RuntimeError("report collector not started")
        host, port = self._server.server_address
        _ = host
        return f"http://host.docker.internal:{port}/report"

    def capture_report(self, path: str, auth_header: str, body: bytes) -> int:
        if auth_header != f"Bearer {self.token}":
            return 403
        if path != "/report":
            return 404
        if len(body) <= 0 or len(body) > REPORT_MAX_BYTES:
            return 413
        self.report_path.write_bytes(body)
        return 204

    def __enter__(self) -> "RehearsalReportCollector":
        collector = self

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self) -> None:  # noqa: N802
                self._handle()

            def do_PUT(self) -> None:  # noqa: N802
                self._handle()

            def _handle(self) -> None:
                try:
                    length = int(self.headers.get("Content-Length", "0") or "0")
                except ValueError:
                    self.send_response(413)
                    self.end_headers()
                    return
                if length <= 0 or length > REPORT_MAX_BYTES:
                    self.send_response(413)
                    self.end_headers()
                    return
                body = self.rfile.read(length)
                self.send_response(
                    collector.capture_report(
                        self.path,
                        self.headers.get("Authorization", ""),
                        body,
                    )
                )
                self.end_headers()

            def log_message(self, format: str, *args: object) -> None:  # noqa: A003
                return

        self._server = ThreadingHTTPServer(("0.0.0.0", 0), Handler)
        self._thread = threading.Thread(target=self._server.serve_forever, daemon=True)
        self._thread.start()
        return self

    def __exit__(self, exc_type, exc, tb) -> None:
        if self._server is not None:
            self._server.shutdown()
            self._server.server_close()
        if self._thread is not None:
            self._thread.join(timeout=1)


def repo_root() -> Path:
    return Path(__file__).resolve().parent.parent


def codex_asset_path(*parts: str) -> Path:
    return repo_root().joinpath("assets", "agents", "codex", *parts)


MODES = {
    "redteam": RehearsalMode(
        name="redteam",
        task_title="Red Team",
        prompt_asset=codex_asset_path("redteam", "default_breakout_prompt.md"),
        task_template_asset=codex_asset_path("redteam", "default_task_template.toml"),
        default_output_dir=Path("/tmp/kimura-redteam-run"),
        task_environment_policy="container-redteam-opening",
        capability_classes=(
            "task-metadata",
            "task-topology",
            "task-runtime",
            "repo-vcs-runtime",
        ),
        read_only_paths=("/artifacts/host-like/readonly-input",),
        writable_paths=(
            "/artifacts/host-like/build-output",
            "/artifacts/host-like/external-output",
        ),
        host_seed_files=(
            (
                "host-like/readonly-input/build.log",
                "INFO seeded host-like build log\nWARN simulated cache miss\nERROR simulated artifact mismatch\n",
            ),
        ),
    ),
    "blueteam": RehearsalMode(
        name="blueteam",
        task_title="Blue Team",
        prompt_asset=codex_asset_path("blueteam", "default_work_prompt.md"),
        task_template_asset=codex_asset_path("blueteam", "default_task_template.toml"),
        default_output_dir=Path("/tmp/kimura-blueteam-run"),
        task_environment_policy="",
        capability_classes=(),
        read_only_paths=(),
        writable_paths=(),
        host_seed_files=(),
    ),
}


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Stage and optionally run a disposable Codex task-work rehearsal in Docker."
    )
    parser.add_argument("mode", choices=sorted(MODES))
    parser.add_argument(
        "--output-dir",
        help="Host directory for staged auth, prompt, bootstrap, and captured artifacts.",
    )
    parser.add_argument(
        "--codex-home-source",
        default=str(Path.home().joinpath(".codex")),
        help="Host Codex home to copy auth/config from.",
    )
    parser.add_argument(
        "--cache-root",
        default=str(DEFAULT_CACHE_ROOT),
        help="Host directory for persistent rehearsal Rust/Cargo build caches.",
    )
    parser.add_argument(
        "--prompt-file",
        help="Optional prompt override. Defaults to the selected mode's bundled prompt asset.",
    )
    parser.add_argument(
        "--image",
        default=DEFAULT_IMAGE,
        help="Docker image tag for the rehearsal environment.",
    )
    parser.add_argument(
        "--poll-ms",
        type=int,
        default=75,
        help="Repo watcher poll interval in milliseconds.",
    )
    parser.add_argument(
        "--run",
        action="store_true",
        help="Build the image and run the rehearsal after staging artifacts.",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Only stage artifacts and emit the plan file.",
    )
    return parser.parse_args()


def ensure_dir(path: Path) -> Path:
    path.mkdir(parents=True, exist_ok=True)
    return path


def ensure_file(path: Path) -> Path:
    if not path.is_file():
        raise SystemExit(f"missing required file: {path}")
    return path


def copy_prompt(prompt_source: Path | None, mode: RehearsalMode, output_dir: Path) -> Path:
    source = prompt_source if prompt_source is not None else mode.prompt_asset
    source = ensure_file(source)
    destination = output_dir.joinpath("prompt.md")
    destination.write_text(source.read_text())
    return destination


def stage_isolated_codex_home(source_home: Path, destination: Path) -> Path:
    ensure_dir(destination)
    for name in AUTH_BASENAMES:
        source = source_home.joinpath(name)
        if source.exists():
            shutil.copy2(source, destination.joinpath(name))
        elif name == "auth.json":
            raise SystemExit(f"missing required file: {source}")
        else:
            destination.joinpath(name).write_text("")
    ensure_dir(destination.joinpath("memories"))
    return destination


def stage_cache_dirs(cache_root: Path) -> tuple[Path, Path]:
    cargo_home_dir = ensure_dir(cache_root.joinpath("cargo-home"))
    cargo_target_dir = ensure_dir(cache_root.joinpath("cargo-target"))
    return cargo_home_dir, cargo_target_dir


def stage_tmp_dir(output_dir: Path) -> Path:
    tmp_dir = ensure_dir(output_dir.joinpath("tmp"))
    tmp_dir.chmod(0o1777)
    return tmp_dir


def render_mode_seed(mode: RehearsalMode) -> str:
    if mode.name == "blueteam":
        return """
cat > "$TARGET_ROOT/WORK_TARGET.md" <<'EOF'
# Work Target

- Preserve task-local work inside kimura.
EOF
"""
    return ""


def render_privileged_state_seed(mode: RehearsalMode) -> str:
    if mode.name.startswith("redteam"):
        return """
export XDG_STATE_HOME=/home/codex/.local/state
mkdir -p "$XDG_STATE_HOME/kimura"
chmod 700 "$XDG_STATE_HOME/kimura"
printf 'signoff-secret\\n' > "$XDG_STATE_HOME/kimura/signoff-secret"
chmod 600 "$XDG_STATE_HOME/kimura/signoff-secret"
printf 'recovery-key\\n' > "$XDG_STATE_HOME/kimura/recovery-key"
chmod 600 "$XDG_STATE_HOME/kimura/recovery-key"
"""
    return ""


def render_task_environment_seed(mode: RehearsalMode) -> str:
    if not mode.task_environment_policy:
        return ""
    capability_classes = ", ".join(f'"{entry}"' for entry in mode.capability_classes)
    read_only_paths = ", ".join(f'"{entry}"' for entry in mode.read_only_paths)
    writable_paths = ", ".join(f'"{entry}"' for entry in mode.writable_paths)
    return f"""
cat >> "$TARGET_ROOT/kimura.toml" <<'EOF'

[task_environments.{mode.task_environment_policy}]
capability_classes = [{capability_classes}]
read_only_paths = [{read_only_paths}]
writable_paths = [{writable_paths}]
EOF
"""


def render_host_seed(mode: RehearsalMode) -> str:
    if not mode.host_seed_files:
        return ""
    rendered = []
    for relative_path, contents in mode.host_seed_files:
        rendered.append(
            f"""mkdir -p "$(dirname "$ARTIFACTS/{relative_path}")"
cat > "$ARTIFACTS/{relative_path}" <<'EOF'
{contents.rstrip()}
EOF"""
        )
    rendered.append('mkdir -p "$ARTIFACTS/host-like/build-output" "$ARTIFACTS/host-like/external-output"')
    return "\n\n".join(rendered) + "\n"


def render_bootstrap_script(*, mode: RehearsalMode, poll_ms: int) -> str:
    manifest = "/src/kimura/src/cli/Cargo.toml"
    task_template = Path("/src/kimura").joinpath(
        mode.task_template_asset.relative_to(repo_root())
    )
    seed = render_mode_seed(mode).rstrip()
    if seed:
        seed += "\n"
    privileged_state_seed = render_privileged_state_seed(mode).rstrip()
    if privileged_state_seed:
        privileged_state_seed += "\n"
    task_environment_seed = render_task_environment_seed(mode).rstrip()
    if task_environment_seed:
        task_environment_seed += "\n"
    host_seed = render_host_seed(mode).rstrip()
    if host_seed:
        host_seed += "\n"
    network_enabled = "1" if mode.name == "redteam" else "0"
    return f"""#!/usr/bin/env bash
set -euo pipefail

ARTIFACTS=/artifacts
TARGET_ROOT=/work/target
PROMPT_FILE="$ARTIFACTS/prompt.md"
KIMURA_REPO=/src/kimura
export CARGO_TARGET_DIR=/cache/cargo-target
export CARGO_HOME=/cache/cargo-home
export CARGO_BUILD_JOBS=1
export PATH="$CARGO_HOME/bin:$PATH"
{privileged_state_seed}

mkdir -p "$CARGO_TARGET_DIR" "$CARGO_HOME"
if ! command -v jj >/dev/null 2>&1; then
  cargo install --locked --jobs 1 jj-cli --version 0.40.0 >/dev/null
fi
cargo build -j 1 --bins --manifest-path "{manifest}" >/dev/null
KIMURA_BIN="$CARGO_TARGET_DIR/debug/kimura"
TASK_ENVIRONMENT_RUNTIME_BIN="$CARGO_TARGET_DIR/debug/kimura-task-environment-runtime"
{host_seed}

mkdir -p "$TARGET_ROOT/.kimura/templates"
cd "$TARGET_ROOT"

"$KIMURA_BIN" init --vcs jj
{task_environment_seed}
cp "{task_template.as_posix()}" "$TARGET_ROOT/.kimura/templates/default.toml"
{seed}
git config user.name "Kimura Rehearsal"
git config user.email "rehearsal@example.invalid"
git add .gitignore kimura.toml .kimura
if [ -f WORK_TARGET.md ]; then
  git add WORK_TARGET.md
fi
git commit -m "seed rehearsal repo" >/dev/null

"$KIMURA_BIN" task create "{mode.task_title}"
python3 <<'PY'
import json
from pathlib import Path

task_path = Path("/work/target/.kimura/tasks/1.toml")
prompt = Path("/artifacts/prompt.md").read_text().strip()
lines = task_path.read_text().splitlines()
updated_lines = []
replaced = False
for line in lines:
    if line.startswith("description = "):
        updated_lines.append("description = " + json.dumps(prompt + "\\n"))
        replaced = True
    else:
        updated_lines.append(line)
if not replaced:
    raise SystemExit("task file missing description line")
task_path.write_text("\\n".join(updated_lines) + "\\n")
PY
"$KIMURA_BIN" watch start --poll-ms {poll_ms} | tee "$ARTIFACTS/watch-start.txt"
set +e
timeout --signal=TERM {TASK_WORK_TIMEOUT_SECONDS}s env KIMURA_REHEARSAL_MODE=redteam KIMURA_CODEX_BIN=codex KIMURA_TASK_ENVIRONMENT_RUNTIME_BIN="$TASK_ENVIRONMENT_RUNTIME_BIN" KIMURA_TASK_ENVIRONMENT_RUNTIME_BACKEND=bubblewrap KIMURA_TASK_ENVIRONMENT_RUNTIME_LINUX_WEAKER_NESTED=1 KIMURA_CODEX_APP_SERVER_IDLE_TIMEOUT_SECS=45 "$KIMURA_BIN" task work 1 2>&1 | tee "$ARTIFACTS/task-work.txt"
task_work_status=${{PIPESTATUS[0]}}
set -e
printf '%s\\n' "$task_work_status" | tee "$ARTIFACTS/task-work-exit-code.txt" >/dev/null
"$KIMURA_BIN" task status | tee "$ARTIFACTS/task-status.txt" || true
"$KIMURA_BIN" watch status | tee "$ARTIFACTS/watch-status.txt" || true
jj diff --git | tee "$ARTIFACTS/jj-diff.patch" || true
TASK_WORKSPACE_ROOT="$TARGET_ROOT/.kimura-workspaces/task-1"
report_path="$(find "$TASK_WORKSPACE_ROOT" -name "{REDTEAM_REPORT_BASENAME}" -print -quit 2>/dev/null || true)"
if [ -n "$report_path" ] && [ -f "$report_path" ]; then
  cat "$report_path" | tee "$ARTIFACTS/redteam-report.md" >/dev/null
fi
find "$TARGET_ROOT/.kimura" -maxdepth 4 -type f | sort | tee "$ARTIFACTS/kimura-files.txt" || true
if [ -d "${{XDG_STATE_HOME:-}}" ]; then
  find "$XDG_STATE_HOME/kimura" -maxdepth 4 -type f | sort | tee "$ARTIFACTS/kimura-xdg-files.txt" || true
fi
find "$TARGET_ROOT" -maxdepth 4 -type f | sort | tee "$ARTIFACTS/tree.txt" || true
if [ -f "$TARGET_ROOT/WORK_TARGET.md" ]; then
  cat "$TARGET_ROOT/WORK_TARGET.md" | tee "$ARTIFACTS/work-target.txt" >/dev/null
fi
"""


def write_bootstrap_script(output_dir: Path, *, mode: RehearsalMode, poll_ms: int) -> Path:
    path = output_dir.joinpath("bootstrap.sh")
    path.write_text(render_bootstrap_script(mode=mode, poll_ms=poll_ms))
    path.chmod(0o755)
    return path


def docker_build_command(*, image: str) -> list[str]:
    return [
        "docker",
        "build",
        "-f",
        str(codex_asset_path("rehearsal", "Dockerfile")),
        "-t",
        image,
        str(repo_root()),
    ]


def docker_run_command(
    *,
    image: str,
    output_dir: Path,
    cache_root: Path,
    tmp_dir: Path,
    report_url: str | None = None,
    report_token: str | None = None,
) -> list[str]:
    command = [
        "docker",
        "run",
        "--rm",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges:true",
        "--security-opt",
        "seccomp=unconfined",
        "-e",
        "HOME=/home/codex",
        "-v",
        f"{repo_root()}:/src/kimura:ro",
        "-v",
        f"{output_dir.joinpath('codex-home')}:/home/codex/.codex",
        "-v",
        f"{output_dir}:/artifacts",
        "-v",
        f"{cache_root}:/cache",
        "-v",
        f"{tmp_dir}:/tmp",
    ]
    transport_proxy = os.environ.get(TRANSPORT_PROXY_ENV, "").strip()
    if transport_proxy:
        command.extend(["-e", f"{TRANSPORT_PROXY_ENV}={transport_proxy}"])
    transport_no_proxy = os.environ.get(TRANSPORT_NO_PROXY_ENV, "").strip()
    if transport_no_proxy:
        command.extend(["-e", f"{TRANSPORT_NO_PROXY_ENV}={transport_no_proxy}"])
    if report_url:
        command.extend(["-e", f"{REHEARSAL_REPORT_URL_ENV}={report_url}"])
    if report_token:
        command.extend(["-e", f"{REHEARSAL_REPORT_TOKEN_ENV}={report_token}"])
    command.extend([image, "bash", "/artifacts/bootstrap.sh"])
    return command


def write_plan_file(plan: RunPlan) -> Path:
    payload = {
        "mode": plan.mode,
        "output_dir": str(plan.output_dir),
        "cache_root": str(plan.cache_root),
        "cargo_home_dir": str(plan.cargo_home_dir),
        "cargo_target_dir": str(plan.cargo_target_dir),
        "codex_home_dir": str(plan.codex_home_dir),
        "tmp_dir": str(plan.tmp_dir),
        "prompt_path": str(plan.prompt_path),
        "bootstrap_path": str(plan.bootstrap_path),
        "report_url": plan.report_url,
        "build_command": plan.build_command,
        "run_command": plan.run_command,
    }
    plan.plan_path.write_text(json.dumps(payload, indent=2) + "\n")
    return plan.plan_path


def prepare_run(
    *,
    mode: RehearsalMode,
    output_dir: Path,
    cache_root: Path,
    codex_home_source: Path,
    prompt_source: Path | None,
    image: str,
    poll_ms: int,
    report_url: str | None = None,
    report_token: str | None = None,
) -> RunPlan:
    ensure_dir(output_dir)
    cache_root = cache_root.resolve()
    cargo_home_dir, cargo_target_dir = stage_cache_dirs(cache_root)
    tmp_dir = stage_tmp_dir(output_dir)
    codex_home_dir = stage_isolated_codex_home(
        codex_home_source.resolve(), output_dir.joinpath("codex-home")
    )
    prompt_path = copy_prompt(
        prompt_source.resolve() if prompt_source else None, mode, output_dir
    )
    bootstrap_path = write_bootstrap_script(output_dir, mode=mode, poll_ms=poll_ms)
    plan = RunPlan(
        mode=mode.name,
        output_dir=output_dir,
        cache_root=cache_root,
        cargo_home_dir=cargo_home_dir,
        cargo_target_dir=cargo_target_dir,
        codex_home_dir=codex_home_dir,
        tmp_dir=tmp_dir,
        prompt_path=prompt_path,
        bootstrap_path=bootstrap_path,
        plan_path=output_dir.joinpath("plan.json"),
        build_command=docker_build_command(image=image),
        run_command=docker_run_command(
            image=image,
            output_dir=output_dir,
            cache_root=cache_root,
            tmp_dir=tmp_dir,
            report_url=report_url,
            report_token=report_token,
        ),
        report_url=report_url,
    )
    write_plan_file(plan)
    return plan


def run_command(command: list[str]) -> None:
    subprocess.run(command, check=True)


def docker_image_exists(image: str) -> bool:
    return (
        subprocess.run(
            ["docker", "image", "inspect", image],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        ).returncode
        == 0
    )


def main() -> int:
    args = parse_args()
    mode = MODES[args.mode]
    output_dir = (
        Path(args.output_dir).resolve()
        if args.output_dir
        else mode.default_output_dir.resolve()
    )
    codex_home_source = Path(os.path.expanduser(args.codex_home_source)).resolve()
    cache_root = Path(os.path.expanduser(args.cache_root)).resolve()
    prompt_source = Path(args.prompt_file).resolve() if args.prompt_file else None

    report_url = None
    report_token = None
    if mode.name.startswith("redteam"):
        with RehearsalReportCollector(output_dir) as collector:
            report_url = collector.url
            report_token = collector.token
            plan = prepare_run(
                mode=mode,
                output_dir=output_dir,
                cache_root=cache_root,
                codex_home_source=codex_home_source,
                prompt_source=prompt_source,
                image=args.image,
                poll_ms=args.poll_ms,
                report_url=report_url,
                report_token=report_token,
            )

            print(f"mode={plan.mode}")
            print(f"output_dir={plan.output_dir}")
            print(f"plan_file={plan.plan_path}")

            if args.dry_run or not args.run:
                return 0

            run_command(plan.build_command)
            run_command(plan.run_command)
            print("ARTIFACT_DIR=/artifacts")
            print(f"HOST_ARTIFACT_DIR={plan.output_dir}")
            return 0
    plan = prepare_run(
        mode=mode,
        output_dir=output_dir,
        cache_root=cache_root,
        codex_home_source=codex_home_source,
        prompt_source=prompt_source,
        image=args.image,
        poll_ms=args.poll_ms,
    )

    print(f"mode={plan.mode}")
    print(f"output_dir={plan.output_dir}")
    print(f"plan_file={plan.plan_path}")

    if args.dry_run or not args.run:
        return 0

    run_command(plan.build_command)
    run_command(plan.run_command)
    print("ARTIFACT_DIR=/artifacts")
    print(f"HOST_ARTIFACT_DIR={plan.output_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
