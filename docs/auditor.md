# tjj Review Signing Model

This is supporting design detail for the review-signing flow.

The filename is legacy. Canonical product terminology now prefers `review` over `audit`.

Canonical living product truth lives in:
- `../_project/SPEC.md`

Audited acceptance is only meaningful if normal execution agents cannot self-approve it.

So the intended model is:
- the signing secret lives in the per-user XDG `tjj` state root
- normal agents cannot read it
- only a dedicated review-signing agent profile can read it
- only that path can emit signed review artifacts

Important trust boundary:
- `tjj` should never accept the raw secret as approval input
- `tjj` should only accept a valid signed review artifact with a passing verdict
- secret access belongs to the auditor path only

Signing split:
- `tjj` owns the artifact format, canonical payload, signing contract, and verification logic
- `tjj-codex` owns the Codex-specific path that is allowed to read the XDG-scoped signing secret and produce a valid artifact

`tjj` can define:
- the audit artifact format
- the signing/verification flow
- the requirement that audited acceptance must verify before close
- the engine-side rule that close trusts artifacts, not chat output or memory

`tjj` cannot, by itself:
- enforce Codex sandbox/file permissions
- stop a misconfigured environment from exposing the signing secret to the wrong agent

So this security model depends on Codex configuration.

In the intended split:
- `tjj` defines and verifies the audit contract
- `tjj-codex` runs the dedicated auditor agent and produces the signed artifact
