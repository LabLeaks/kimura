# ARCHITECTURE

These assets belong to the Codex task-launch preset bundle inside `kimura`.

They are static preset resources, not the task work contract itself. The
task-owned launch contract lives in `specs/`, and the preset implementation lives under
`src/cli/src/presets/codex.rs`.

@area KIMURA.RUNTIME.TASK_LAUNCH.PRESETS
Named launch preset surfaces.

@module KIMURA.RUNTIME.TASK_LAUNCH.PRESETS.CODEX.ASSETS
Static Codex preset assets such as instruction text, config templates, and red-team or blue-team container rehearsal fixtures consumed by kimura-owned task work and review launch.
