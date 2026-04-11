# tjj Schemas

This is supporting schema/reference material.

Canonical living product truth lives in:
- [`../_project/SPEC.md`](../_project/SPEC.md)

## Repo Config

Repo-local config lives in:
- `.tjj.toml`

Fresh scaffolding currently includes:
- `[repo]`
- `[jj]`
- `[tasks]`
- `[enforcement]`
- `[reviewers]`
- `[defaults]`

## Task File

Task files live in:
- `.tjj/tasks/<task-id>.toml`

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

Legacy values such as `programmatic` and `audited` are compatibility input only and should not be authored in new docs or new templates.

## Review Artifacts

Durable review artifacts live in:
- `.tjj/reviews/<task-id>/<review-id>.json`

Failed review feedback archives live in:
- `.tjj/reviews/<task-id>/failures/<review-id>/`

These artifacts are machine-produced and signed by the privileged signoff path.

## Local Runtime State

Operational runtime state lives in:
- `.tjj/workspaces/`
- `.tjj/runtime/ids/`
- `.tjj/runtime/leases/`
- `.tjj/runtime/local/`
- `.tjj/runtime/watch/`

Sensitive signing material does not live in the repo.
It lives under the user-local XDG `tjj` state root.
