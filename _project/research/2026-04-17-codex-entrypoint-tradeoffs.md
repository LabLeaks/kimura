# Codex Entrypoint Tradeoffs

This note compares the two Codex entrypoint families we are currently
considering for the Codex-specific adapter:

- non-interactive `codex exec`
- session-capable `codex app-server`

It exists to support an implementation decision. It is not the product
contract.

## Decision Frame

The product principle is stable:

- default `kimura` automation should stay fire-and-forget
- task work should run from a tight prepared task package
- routine live steering should not be the default execution model

That principle does **not** decide the Codex transport by itself. It only tells
us what success looks like:

- unattended launch
- realistic task-context execution
- durable result capture
- enough observability to understand success and failure
- minimal extra complexity

The Codex adapter can support more than one entrypoint family as long as:
- `kimura` core stays generic
- the main path stays aligned with the fire-and-forget product model

## Option A: `codex exec`

### What it is

`codex exec` is the narrow non-interactive CLI path.

It is good at:
- one-shot prompts
- batch work
- CI or scripted runs
- tiny sandbox repros
- compact output capture

### Pros

1. Strongest fit with fire-and-forget
   - one launch
   - one prompt/context package
   - one result

2. Simpler harnessing
   - no thread protocol
   - no event transport protocol to implement
   - easy stdout/stderr and artifact capture

3. Cheaper to reason about
   - easier to diff invocation shape
   - easier to reproduce small failures
   - easier to keep batch/fallback support

4. Useful even if not chosen as the main path
   - remains the best tiny repro surface
   - remains the obvious fallback mode

### Cons

1. It is not obviously the same runtime shape as the normal interactive CLI
   - we already found that our current red-team harness is exercising `exec`
     while the live preset launches top-level `codex`
   - this creates evidence drift

2. Our current sandbox findings are currently strongest on `exec`, not on the
   interactive/session path
   - that makes `exec` useful for debugging
   - but it also means `exec` may expose quirks that are not the same as the
     real long-lived session model

3. Less natural for richer future session features
   - interruption
   - thread reuse
   - structured streaming observation
   - injected continuation items

4. If `exec` is internally a different substrate, it may never fully match the
   live task-session fidelity we want

### Best use even if not primary

Keep `exec` for:
- batch/fallback execution
- tiny sandbox repros
- regression tests for the narrow path

## Option B: `codex app-server`

### What it is

`codex app-server` exposes a session-capable JSON-RPC protocol.

From the local schema in `codex-cli 0.121.0`, it supports:
- thread start
- turn start
- turn interrupt
- thread item injection
- streamed notifications for turn/item/command output

### Pros

1. Closer to a real long-lived Codex session
   - better candidate for the main realistic harness
   - better chance of matching the live interactive/runtime shape

2. Better observability
   - event stream
   - command output deltas
   - item lifecycle
   - plan updates

3. Better control when needed
   - interrupt support exists
   - item injection exists
   - thread lifecycle exists

4. Cleaner separation of concerns
   - `kimura` can still stay fire-and-forget at the product level
   - the Codex adapter can use a richer substrate underneath without pushing
     those details into core product behavior

### Cons

1. More implementation complexity
   - JSON-RPC transport
   - session lifecycle bookkeeping
   - event handling
   - harness protocol client

2. The typed sandbox surface is coarser than hoped
   - the schema exposes `sandboxPolicy`
   - but only through coarse modes like `workspaceWrite`, `readOnly`,
     `dangerFullAccess`, and `externalSandbox`
   - it does not obviously expose the fine-grained filesystem profile path we
     were trying to drive through CLI config

3. Easier to overbuild supervision features we do not actually want
   - the protocol invites steering and intervention
   - if we are not disciplined, we could drift away from the fire-and-forget
     product model

4. More moving parts in the short term
   - the initial spike cost is clearly higher than `exec`

### Best use even if not immediate primary

Use `app-server` for:
- realistic session-fidelity spikes
- the main red-team/blue-team evolution path if `exec` proves too lossy
- future long-lived Codex session support inside the adapter

### Firsthand evidence

The main reasons `app-server` remains a serious candidate are now firsthand, not
speculative:
- we successfully initialized it over stdio
- we successfully created a thread with an isolated writable `CODEX_HOME`
- we successfully started a turn and observed streamed lifecycle notifications
- we successfully interrupted a live turn and saw it complete with
  `status = "interrupted"`

Additional firsthand caveat:
- a real startup `default_permissions` profile on macOS changes both `exec` and
  `app-server` materially before any live work turn succeeds
- on `app-server`, thread creation shifts into a more restricted sandbox shape
  and then runs into managed-network-proxy setup errors
- on `exec`, even a control profile with no deny rules still breaks the
  Responses transport with repeated DNS lookup failures
- more importantly, `exec` appears to have a broader hidden dependency on
  ambient `~/.codex` state than `app-server` does:
  - `app-server` can initialize and run live turns from an isolated empty
    `CODEX_HOME`
  - `exec` fails DNS/transport from an isolated empty `CODEX_HOME`
  - seeding auth metadata changes the backend host it targets
    (`api.openai.com` -> `chatgpt.com/backend-api`) but does not restore a
    healthy run

So the transport and sandbox questions are still coupled in practice on the
current macOS Codex CLI path.

This is the strongest direct evidence we have so far for a realistic Codex
session substrate.

## Current Evidence

Today we know:

1. `exec` is the current easiest repro substrate.
   - it gave us the sharpest sandbox/path findings so far

2. `exec` is also the current source of evidence drift.
   - the live preset is not actually using it
   - the current Docker harness is

3. `app-server` looks structurally better for fidelity.
   - the protocol surface matches the kind of session lifecycle we would want
     for a realistic adapter

4. `app-server` does **not** automatically solve the sandbox problem.
   - its typed sandbox model currently looks coarser than the filesystem
     profile model we were trying to use

## Recommendation

Use both, but stop splitting the main security investigation evenly between
them.

### Main recommendation

1. Treat `app-server` as the main Codex adapter and security-investigation
   path.
   - realistic Codex session substrate
   - likely better match for the live preset family
   - better basis for red-team and blue-team once the spike is proven

2. Keep `exec` only as a narrow secondary path.
   - tiny repros
   - batch or fallback use
   - not the main basis for sandbox conclusions while the isolated-home runtime
     behavior remains this different

3. Do **not** let session capability change the product philosophy.
   - default `kimura` automation should still be fire-and-forget
   - manual supervision remains a separate user workflow

### Short-term implementation sequence

1. Build the Codex red-team and blue-team harnesses around `app-server`.
2. Keep `exec` only for targeted lower-level repros when a session finding
   needs a smaller control case.
3. Prove:
   - initialize
   - thread start
   - turn start
   - streamed notifications
   - interrupt
4. Test whether thread start `config` can carry the Codex config keys we care
   about.
5. Then decide whether the sandbox boundary can live inside the Codex session
   config or needs an outer `kimura`-owned enforcement layer.

## Bottom Line

If we only cared about simplicity, `exec` would win.

If we care about fidelity to a real Codex session, `app-server` looks like the
better long-term substrate.

Given the current mismatch between the live preset and the rehearsal harness,
and the stronger isolated-home behavior on `app-server`, the best path is:
- make `app-server` the main Codex investigation surface
- keep `exec` narrow and secondary
- choose the main Codex adapter substrate based on fidelity and hermetic
  session behavior, not on whether it makes live steering possible
