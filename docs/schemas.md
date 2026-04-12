# kimura Schemas

This is supporting schema/reference material.

Canonical living product truth lives in:
- [`../specs/`](../specs/)

## Repo Config

Repo-local config lives in:
- `.kimura.toml`

Fresh scaffolding currently includes:
- `[repo]`
- `[jj]`
- `[tasks]`
- `[enforcement]`
- `[reviewers]`
- `[defaults]`

## Task File

Task files live in:
- `.kimura/tasks/<task-id>.toml`

Important task-file sections:
- identity and status
- immutable contract digest
- description and planned work
- `[context]`
- `[jj]`
- `[[do_history]]`
- `[[archived_tries]]`
- `[[acceptance]]`
- `[closeout]`

Current implementation still stores the acceptance contract under `[[acceptance]]`, but user-facing semantics are:
- `type = "check"`
- `type = "review"`

## Review Artifacts

Durable review artifacts live in:
- `.kimura/reviews/<task-id>/<review-id>.json`

Failed review feedback archives live in:
- `.kimura/reviews/<task-id>/failures/<review-id>/`

These artifacts are machine-produced and signed by the privileged signoff path.

## Local Runtime State

Operational runtime state lives in:
- `.kimura/workspaces/`
- `.kimura/runtime/ids/`
- `.kimura/runtime/leases/`
- `.kimura/runtime/local/`
- `.kimura/runtime/watch/`

Sensitive signing material does not live in the repo.
It lives under the user-local XDG `kimura` state root.

That user-local state now includes:
- task-workspace session credentials or verifier material for normal `do` / `try` / `done` lifecycle control
- the separate privileged review-signing secret
