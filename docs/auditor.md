# tjj Auditor Model

This is supporting design detail for the auditor flow.

Canonical living product truth lives in:
- `../_project/SPEC.md`

Audited acceptance is only meaningful if normal execution agents cannot self-approve it.

So the intended model is:
- `.tjj-secret` exists at the repo root
- normal agents cannot read it
- only a dedicated auditor agent profile can read it
- only that auditor can emit signed audit artifacts

Important trust boundary:
- `tjj` should never accept the raw secret as approval input
- `tjj` should only accept a valid signed audit artifact with a passing verdict
- secret access belongs to the auditor path only

Signing split:
- `tjj` owns the artifact format, canonical payload, signing contract, and verification logic
- `tjj-codex` owns the Codex-specific path that is allowed to read `.tjj-secret` and produce a valid artifact

`tjj` can define:
- the audit artifact format
- the signing/verification flow
- the requirement that audited acceptance must verify before close
- the engine-side rule that close trusts artifacts, not chat output or memory

`tjj` cannot, by itself:
- enforce Codex sandbox/file permissions
- stop a misconfigured environment from exposing `.tjj-secret` to the wrong agent

So this security model depends on Codex configuration.

In the intended split:
- `tjj` defines and verifies the audit contract
- `tjj-codex` runs the dedicated auditor agent and produces the signed artifact
