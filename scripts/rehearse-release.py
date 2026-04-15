#!/usr/bin/env python3
# @module KIMURA.DISTRIBUTION.RELEASE_REHEARSAL
# Local release rehearsal in `scripts/rehearse-release.py`.
# @fileimplements KIMURA.DISTRIBUTION.RELEASE_REHEARSAL

from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import json
import subprocess
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from distribution_module import (
    GITHUB_REPOSITORY,
    HOMEBREW_FORMULA_PATH,
    HOMEBREW_TAP_REPOSITORY,
    repo_root,
    tool_available,
)
from release_tooling import package_version


def run_release_dry_run(root: Path, version: str) -> dict:
    result = subprocess.run(
        [
            sys.executable,
            str(SCRIPT_DIR / "tag-release.py"),
            version,
            "--dry-run",
            "--allow-existing-tag",
        ],
        cwd=root,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        sys.stderr.write(result.stderr)
        raise SystemExit(result.returncode)
    return json.loads(result.stdout)


def main() -> int:
    root = repo_root()
    version = package_version(root)
    release_plan = run_release_dry_run(root, version)

    payload = {
        "version": version,
        "tag": release_plan["tag"],
        "github_repository": GITHUB_REPOSITORY,
        "homebrew_tap_repository": HOMEBREW_TAP_REPOSITORY,
        "homebrew_formula_path": HOMEBREW_FORMULA_PATH,
        "required_tools": [
            {"name": name, "installed": tool_available(name)}
            for name in ("python3", "jj", "gh", "bash")
        ],
        "required_files": [
            {
                "path": ".github/workflows/release.yml",
                "exists": root.joinpath(".github/workflows/release.yml").is_file(),
            },
            {
                "path": "scripts/release-assets.json",
                "exists": root.joinpath("scripts/release-assets.json").is_file(),
            },
            {
                "path": "scripts/verify-github-release-published.sh",
                "exists": root.joinpath("scripts/verify-github-release-published.sh").is_file(),
            },
            {
                "path": "scripts/update-homebrew-formula.py",
                "exists": root.joinpath("scripts/update-homebrew-formula.py").is_file(),
            },
            {
                "path": "scripts/verify-homebrew-formula.sh",
                "exists": root.joinpath("scripts/verify-homebrew-formula.sh").is_file(),
            },
        ],
        "release_plan": release_plan,
    }
    print(json.dumps(payload, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
