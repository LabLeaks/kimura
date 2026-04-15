# Contributing

This repo ships the public agent-facing engineering standards that task work
should follow.

Core references:
- `README.md` for product model and operational surfaces
- `AGENTS.md` for workflow, contract, and verification rules
- `specs/` for the exact live and `@planned` product contract

Implementation rules:
- Keep command parsing and validation separate from domain logic.
- Keep result rendering focused on user-visible outcomes.
- Keep output and side-effect orchestration at the edge.
- Prefer small, composable domain helpers over monolithic command handlers.
- Keep command handlers thin and push shape-specific logic into focused modules.
- Prefer typed parsing and typed render models over stringly glue code.

Verification rules:
- Run `mise exec -- special lint` after contract-affecting changes.
- Prefer `mise exec rust@stable -- cargo test` or targeted Rust verification for touched behavior.
- Add or update honest proof attachments when normative behavior changes.
- Do not rely on unspecced smoke coverage when a contract can be proved directly.
