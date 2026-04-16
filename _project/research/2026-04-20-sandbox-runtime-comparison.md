# Sandbox Runtime Comparison

Date: 2026-04-20

## Question

After the host macOS sandbox path in `kimura` triggered a kernel panic, should `kimura`
keep iterating its current custom seatbelt approach, or simplify toward the shape used by
other agent CLIs?

Repos inspected:

- `claw-code`
- `yasasbanukaofficial/claude-code`
- `anthropic-experimental/sandbox-runtime`

## Findings

### `claw-code`

`claw-code` is the honesty baseline.

- Its Linux path has a real sandbox launcher.
- Its macOS fallback is not a real filesystem sandbox.
- The repo explicitly documents that the old macOS `filesystem_active=true,
  filesystem_mode=workspace-only` surface was misleading because the fallback only rebased
  `HOME` and `TMPDIR`.

That means `claw-code` chooses a simpler truth surface over pretending host enforcement is
present when it is not.

### `yasasbanukaofficial/claude-code`

This repo has a much more developed sandbox and permission model, but the key architectural
lesson is not "copy this exact macOS implementation." The important parts are:

- one central sandbox adapter
- one merged runtime config for filesystem and network policy
- a separate first-class permission/rule layer
- explicit startup semantics for `enabled but unavailable`
- explicit weaker/degraded modes instead of burying them inside tool-specific launch code

### `anthropic-experimental/sandbox-runtime`

The runtime confirms the same shape:

- a standalone runtime package
- native OS sandboxing primitives (`sandbox-exec` on macOS, `bubblewrap` on Linux)
- proxy-mediated network control
- one centralized manager instead of per-preset sandbox assembly

It is materially cleaner than `kimura`'s previous custom `codex_session` path, which had
grown a preset-local tangle of:

- seatbelt quoting/rendering
- path alias and metadata lineage handling
- launch-profile emission
- task capability interpretation
- session launch composition

## Conclusion

`kimura` was overcomplicating the wrong layer.

The right split is:

- `kimura` owns task/review authority, task-environment policy, and workflow semantics
- a dedicated runtime seam owns sandbox backend assembly
- degraded or unavailable sandbox modes must be explicit

This does **not** mean `kimura` should vendor the TypeScript runtime directly. It does mean
`kimura` should borrow its architectural shape:

1. centralize task-environment runtime assembly
2. stop embedding backend-specific sandbox details directly in presets
3. keep permission/workflow closure separate from sandbox closure
4. keep container red-team as the primary hostile isolation surface

## Current State

The old bespoke host-macOS sandbox path is gone.

`kimura` now has:

- a first-party Rust runtime manager
- one versioned runtime request shape
- one central `sandbox` config object for filesystem/network policy
- centralized backend selection for `passthrough`, `seatbelt`, and `bubblewrap`

That means backend-specific launch behavior no longer lives inside preset assembly.

## Linux Host Validation

Real Linux-host validation on `spotless-1` clarified the next important requirement.

On that Ubuntu/KVM VPS:

- `bubblewrap` was installed and runnable
- unprivileged user namespaces were blocked for ordinary users
- plain user `bwrap` failed with uid-map errors
- root `bwrap` worked
- a temporary helper-capable setuid-root `bwrap` copy also worked for the ordinary user

So the real Linux conclusion is not "bubblewrap is dead on simple VPSes." It is:

- hosts such as Ubuntu VPSes may block unprivileged user namespaces
- the Linux backend must therefore support helper-capable `bubblewrap`
- when no helper-capable path is configured, the runtime must fail closed with explicit
  guidance instead of surfacing low-signal raw `bwrap` errors

That is now the implemented direction in `kimura`'s Linux runtime manager.

Follow-up validation on `spotless-1` then proved the supported path end to end:

- `sudo kimura runtime install-linux-bwrap-helper --force`
- installed `/usr/local/libexec/kimura/bwrap-helper` as `4755 root:root`
- the same runtime probe succeeded afterward with no helper env override

So the Linux-host story is now:

- direct host Linux support is viable
- Ubuntu-style userns restrictions require a helper-capable `bubblewrap` path
- `kimura` now has a supported canonical helper install path instead of relying on ad hoc
  temporary copies or one-off env overrides

## Linux Host Session Validation

The next validation step ran the real session-backed `codex-work-networked` and
`codex-review-networked` presets on `spotless-1` using:

- the first-party Rust runtime manager
- the Linux `bubblewrap` backend
- the installed canonical helper path

The first host run surfaced an important `kimura` bug rather than a backend
failure:

- in-session `kimura do` failed with a task-workspace session credential mismatch
- watcher reconciliation restored `WORK_TARGET.md`

That turned out to be a launch-env bug, not a Linux sandbox bug:

- the session path was isolating XDG state for Codex
- but in-session `kimura` workflow commands still needed the ambient
  `KIMURA_STATE_ROOT`
- once `KIMURA_STATE_ROOT` was pinned explicitly, direct in-session workflow
  auth used the correct authority state again

The next host run then surfaced a second issue:

- the Codex app-server turn still behaved as if an inner Linux sandbox was
  active
- file writes appeared process-local only
- manual `kimura do` succeeded when run directly with the same `KIMURA_*` env

That traced to the Codex launch shape:

- `kimura` was only requesting `danger-full-access` at the app-server thread
  layer
- it was **not** launching the Codex CLI itself with the top-level
  `--dangerously-bypass-approvals-and-sandbox` flag

After adding that top-level Codex launch flag, the real host validation
completed end to end:

- ordinary `task work` opened `kimura do`, edited `WORK_TARGET.md`, and closed
  with `kimura done`
- the workspace edit persisted durably
- review consumed the wire audit as process evidence
- `kimura task check 1` passed
- `kimura task accept 1` succeeded
- the accepted state persisted in the runtime sidecar as designed

So the current honest Linux host result is:

- helper-backed `bubblewrap` works on a real Ubuntu-style VPS host
- the centralized Rust runtime manager is sufficient for real host work/review
- the remaining Linux issue is a noisy Codex startup warning about its own
  bubblewrap/userns expectations, not a functional blocker for the
  session-backed `kimura` path
