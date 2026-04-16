# @module KIMURA.DISTRIBUTION
# Distribution and release automation tooling.
# @fileimplements KIMURA.DISTRIBUTION
from __future__ import annotations

import shutil
from pathlib import Path

GITHUB_REPOSITORY = "LabLeaks/kimura"
HOMEBREW_TAP_REPOSITORY = "LabLeaks/homebrew-tap"
HOMEBREW_FORMULA_PATH = "Formula/kimura.rb"


def repo_root() -> Path:
    return Path(__file__).resolve().parent.parent


def tool_available(name: str) -> bool:
    return shutil.which(name) is not None
