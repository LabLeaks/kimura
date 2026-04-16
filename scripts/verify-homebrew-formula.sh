#!/usr/bin/env bash
# @module KIMURA.DISTRIBUTION.HOMEBREW_CHECK
# Homebrew release/install verification in `scripts/verify-homebrew-formula.sh`.
# @fileimplements KIMURA.DISTRIBUTION.HOMEBREW_CHECK

set -euo pipefail

cd "$(dirname "$0")/.."

eval "$(
python3 - <<'PY'
from pathlib import Path
import shlex
import sys

sys.path.insert(0, str(Path("scripts").resolve()))

from distribution_module import GITHUB_REPOSITORY, HOMEBREW_FORMULA_PATH, HOMEBREW_TAP_REPOSITORY
from release_tooling import package_version

root = Path.cwd()
print(f"version={shlex.quote(package_version(root))}")
print(f"github_repository={shlex.quote(GITHUB_REPOSITORY)}")
print(f"homebrew_tap_repository={shlex.quote(HOMEBREW_TAP_REPOSITORY)}")
print(f"homebrew_formula_path={shlex.quote(HOMEBREW_FORMULA_PATH)}")
PY
)"

release_json="$(gh release view "v${version}" --repo "${github_repository}" --json assets)"
formula="$(gh api "repos/${homebrew_tap_repository}/contents/${homebrew_formula_path}" --jq .content | base64 --decode)"

FORMULA_TEXT="$formula" python3 - "$version" "$release_json" <<'PY'
import json
import os
import sys
from pathlib import Path

version = sys.argv[1]
release = json.loads(sys.argv[2])
formula = os.environ["FORMULA_TEXT"]

assets = {asset["name"]: asset for asset in release["assets"]}
required = set(
    json.loads(Path("scripts/release-assets.json").read_text())["homebrew_formula_archives"]
)
missing = sorted(required - assets.keys())

def fail(message, details):
    raise SystemExit(f"{message}: {details}")

if missing:
    fail("missing required release assets for Homebrew formula", missing)
if "class Kimura < Formula" not in formula:
    fail("formula class declaration missing", "class Kimura < Formula")
if f'version "{version}"' not in formula:
    fail("formula version mismatch", version)
if 'bin.install "kimura"' not in formula:
    fail("formula no longer installs kimura", formula)

for name in sorted(required):
    asset = assets[name]
    sha256 = asset["digest"].removeprefix("sha256:")
    if not asset["digest"].startswith("sha256:"):
        fail("release asset digest is not sha256", asset)
    if asset["url"] not in formula:
        fail("formula is missing release asset url", asset["url"])
    if f'sha256 "{sha256}"' not in formula:
        fail("formula is missing release asset sha256", sha256)
PY
