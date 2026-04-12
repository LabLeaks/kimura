#!/usr/bin/env bash
# @verifies QUALITY.RUST.CLIPPY.SPEC_OWNED

set -euo pipefail

cd "$(dirname "$0")/../src/cli"

exec mise exec rust@stable -- cargo clippy --all-targets --all-features -- -D warnings
