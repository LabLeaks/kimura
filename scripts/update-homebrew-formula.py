#!/usr/bin/env python3
# @module KIMURA.DISTRIBUTION.HOMEBREW_UPDATE
# Homebrew formula update in `scripts/update-homebrew-formula.py`.
# @fileimplements KIMURA.DISTRIBUTION.HOMEBREW_UPDATE

from __future__ import annotations

import sys

sys.dont_write_bytecode = True

import base64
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
)
from release_tooling import normalize_tag, package_version, run_checked

FORMULA_DESC = "Task-first workflow engine on top of jj"
FORMULA_HOMEPAGE = f"https://github.com/{GITHUB_REPOSITORY}"
ARCHIVE_ORDER = [
    "kimura-x86_64-apple-darwin.tar.xz",
    "kimura-aarch64-apple-darwin.tar.xz",
    "kimura-x86_64-unknown-linux-gnu.tar.xz",
    "kimura-aarch64-unknown-linux-gnu.tar.xz",
]


def repo_root() -> Path:
    return Path(__file__).resolve().parent.parent


def release_assets(root: Path, tag: str) -> dict[str, dict]:
    payload = json.loads(
        run_checked(
            root,
            ["gh", "release", "view", tag, "--repo", GITHUB_REPOSITORY, "--json", "assets"],
        )
    )
    return {asset["name"]: asset for asset in payload["assets"]}


def formula_file(root: Path) -> tuple[str | None, str | None]:
    result = subprocess.run(
        ["gh", "api", f"repos/{HOMEBREW_TAP_REPOSITORY}/contents/{HOMEBREW_FORMULA_PATH}"],
        cwd=root,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        diagnostics = "\n".join(part for part in (result.stdout, result.stderr) if part).strip()
        if "404" in diagnostics or "Not Found" in diagnostics:
            return None, None
        if result.stderr:
            sys.stderr.write(result.stderr)
        raise SystemExit(result.returncode)

    payload = json.loads(result.stdout)
    content = base64.b64decode(payload["content"]).decode()
    return content, str(payload["sha"])


def release_asset_names(root: Path) -> list[str]:
    payload = json.loads(root.joinpath("scripts/release-assets.json").read_text())
    return list(payload["homebrew_formula_archives"])


def asset_sha256(asset: dict) -> str:
    digest = str(asset["digest"])
    if not digest.startswith("sha256:"):
        raise SystemExit(f"release asset digest is not sha256: {asset}")
    return digest.removeprefix("sha256:")


def build_formula(version: str, assets: dict[str, dict]) -> str:
    def archive_url(name: str) -> str:
        return str(assets[name]["url"])

    def archive_sha(name: str) -> str:
        return asset_sha256(assets[name])

    return f"""# typed: false
# frozen_string_literal: true

class Kimura < Formula
  desc "{FORMULA_DESC}"
  homepage "{FORMULA_HOMEPAGE}"
  version "{version}"

  on_macos do
    if Hardware::CPU.intel?
      url "{archive_url('kimura-x86_64-apple-darwin.tar.xz')}"
      sha256 "{archive_sha('kimura-x86_64-apple-darwin.tar.xz')}"

      define_method(:install) do
        bin.install "kimura"
      end
    end

    if Hardware::CPU.arm?
      url "{archive_url('kimura-aarch64-apple-darwin.tar.xz')}"
      sha256 "{archive_sha('kimura-aarch64-apple-darwin.tar.xz')}"

      define_method(:install) do
        bin.install "kimura"
      end
    end
  end

  on_linux do
    if Hardware::CPU.intel? && Hardware::CPU.is_64_bit?
      url "{archive_url('kimura-x86_64-unknown-linux-gnu.tar.xz')}"
      sha256 "{archive_sha('kimura-x86_64-unknown-linux-gnu.tar.xz')}"

      define_method(:install) do
        bin.install "kimura"
      end
    end

    if Hardware::CPU.arm? && Hardware::CPU.is_64_bit?
      url "{archive_url('kimura-aarch64-unknown-linux-gnu.tar.xz')}"
      sha256 "{archive_sha('kimura-aarch64-unknown-linux-gnu.tar.xz')}"

      define_method(:install) do
        bin.install "kimura"
      end
    end
  end

  test do
    system "#{{bin}}/kimura", "--help"
  end
end
"""


def main() -> int:
    root = repo_root()
    version = package_version(root)
    tag = normalize_tag(version)
    assets = release_assets(root, tag)
    required = release_asset_names(root)
    missing = sorted(set(required) - assets.keys())
    if missing:
        raise SystemExit(f"missing required release assets for Homebrew formula: {missing}")

    _, sha = formula_file(root)
    formula = build_formula(version, assets)
    encoded = base64.b64encode(formula.encode()).decode()
    command = [
        "gh",
        "api",
        f"repos/{HOMEBREW_TAP_REPOSITORY}/contents/{HOMEBREW_FORMULA_PATH}",
        "--method",
        "PUT",
        "-f",
        f"message={'Update' if sha else 'Create'} {HOMEBREW_FORMULA_PATH} for {tag}",
        "-f",
        f"content={encoded}",
        "-f",
        "branch=main",
    ]
    if sha:
        command.extend(["-f", f"sha={sha}"])
    run_checked(root, command)
    action = "Updated" if sha else "Created"
    print(f"{action} {HOMEBREW_TAP_REPOSITORY}/{HOMEBREW_FORMULA_PATH} for {tag}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
