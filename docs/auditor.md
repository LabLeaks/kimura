# tjj Review Signing Model

This is supporting design detail for the review/signoff flow.

Canonical living product truth lives in:
- [`../_project/SPEC.md`](../_project/SPEC.md)

The filename is legacy.

## Trust Boundary

The intended model is:
- the signing secret lives in the per-user XDG `tjj` state root
- normal coding/execution agents cannot read it
- only a dedicated privileged reviewer/signer path can read it
- only that path can emit signed review artifacts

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
  - never closes the task

- `task close`
  - may run checks
  - verifies required signoffs
  - never signs

## Ownership Split

- `tjj` owns artifact format, digest/signature verification, and close-time enforcement
- `tjj-codex` owns the privileged reviewer/signer execution path in Codex environments
