# kimura Scripts

This directory holds narrow owned tooling surfaces, not a catch-all smoke area.

Current real script families:
- distribution and release tooling:
  - `tag-release.py`
  - `update-homebrew-formula.py`
  - `verify-github-release-published.sh`
  - `verify-homebrew-formula.sh`
  - `release-assets.json`
- release review tooling:
  - `review-rust-release-style.py`
  - `release_review_pipeline.py`
  - `release_review_context.py`
  - `release_review_planning.py`
  - `release_review_contract.py`
  - `release_tooling.py`
  - `rust-release-review.schema.json`
- quality checks:
  - `verify-rust-clippy.sh`
  - `codex_container_rehearsal.py`
The implementation target for shipped CLI behavior is the Rust CLI under `../src/cli/`.
Behavioral guarantees should live in `specs/` and be proved by spec-attached Rust tests or narrow verify scripts, not by an unspecced omnibus smoke script.
