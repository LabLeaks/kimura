#!/usr/bin/env bash
# @module KIMURA.DISTRIBUTION.GITHUB_RELEASE_CHECK
# GitHub release publication verification in `scripts/verify-github-release-published.sh`.
# @fileimplements KIMURA.DISTRIBUTION.GITHUB_RELEASE_CHECK

set -euo pipefail

cd "$(dirname "$0")/.."

eval "$(
python3 - <<'PY'
from pathlib import Path
import shlex
import sys

sys.path.insert(0, str(Path("scripts").resolve()))

from distribution_module import GITHUB_REPOSITORY
from release_tooling import package_version

root = Path.cwd()
print(f"version={shlex.quote(package_version(root))}")
print(f"github_repository={shlex.quote(GITHUB_REPOSITORY)}")
PY
)"

release_json="$(gh release view "v${version}" --repo "${github_repository}" --json tagName,isDraft,isPrerelease,assets)"

python3 - "$version" "$release_json" <<'PY'
import json
import sys
from pathlib import Path

version = sys.argv[1]
release = json.loads(sys.argv[2])
expected_assets = set(
    json.loads(Path("scripts/release-assets.json").read_text())["github_release_assets"]
)
asset_names = {asset["name"] for asset in release["assets"]}
expected_prerelease = "-" in version

def fail(message, details):
    raise SystemExit(f"{message}: {details}")

if release["tagName"] != f"v{version}":
    fail("release tag mismatch", release)
if release["isDraft"] is not False:
    fail("release is still a draft", release)
if release["isPrerelease"] is not expected_prerelease:
    fail("release prerelease state mismatch", release)
if asset_names != expected_assets:
    fail(
        "release assets did not match expected set",
        {
            "missing": sorted(expected_assets - asset_names),
            "unexpected": sorted(asset_names - expected_assets),
        },
    )
PY
