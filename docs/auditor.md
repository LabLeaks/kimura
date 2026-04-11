# tjj Review Signing Model

This is supporting design detail for the review/signoff flow.

Canonical living product truth lives in:
- [`../_project/SPEC.md`](../_project/SPEC.md)

The filename is legacy.

## Trust Boundary

The intended model is:
- the signing secret lives in the per-user XDG `tjj` state root
- `tjj` keeps it out of repo-local state and verifies signed artifacts
- a dedicated privileged reviewer/signer path may read it and emit signed review artifacts
- ordinary coding/execution agents should be denied that path by external agent policy/sandboxing, not by pretending the CLI alone can enforce identity separation

`tjj` must trust:
- valid signed pass artifacts

`tjj` must not trust:
- raw secret input
- chat output
- memory of a prior review

## Command Split

- `task review`
  - prepares the canonical review packet
  - usable by humans or agents
  - does not sign

- `task signoff`
  - privileged signing step
  - may emit pass or fail artifacts
  - never accepts the task

- `task accept`
  - may run checks
  - verifies required signoffs
  - never signs

## Ownership Split

- `tjj` owns artifact format, digest/signature verification, and accept-time enforcement
- agent integrations such as `tjj-codex` should install the privileged reviewer/signer defaults and policy at the project level
