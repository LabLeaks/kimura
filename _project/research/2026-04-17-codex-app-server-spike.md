# Codex App-Server Spike

This note captures the first focused look at `codex app-server` as a possible
Codex-specific adapter substrate for `kimura`.

It is not the product contract. `specs/` remains canonical.

## Why This Spike Exists

Two conclusions are already stable:

1. The main `kimura` automation model should stay fire-and-forget.
2. The current red-team harness is exercising `codex exec`, while the live
   `codex-work` preset launches top-level interactive `codex`.

That means we need a Codex-specific substrate that is:
- scriptable enough for harnesses and orchestration
- close to a real long-lived Codex session
- still cleanly isolated inside the Codex adapter layer instead of leaking
  Codex protocol details into `kimura` core

`codex app-server` is the most promising local surface we found for that role.

## What We Inspected

From `codex-cli 0.121.0`:
- `codex app-server --help`
- `codex app-server generate-json-schema --out ...`

The generated schema exposed a v2 protocol with thread, turn, command, and
notification objects.

## Useful Protocol Shapes

### Thread start

`ThreadStartParams` includes:
- `cwd`
- `sandbox`
- `approvalPolicy`
- `developerInstructions`
- `baseInstructions`
- `config`
- `model`
- `ephemeral`

This looks like the right place to map task-level launch context into a
Codex-specific session.

### Turn start

`TurnStartParams` includes:
- `threadId`
- `input`
- per-turn `cwd`
- `approvalPolicy`
- `sandboxPolicy`
- `model`

This maps well onto:
- one prepared task session
- one submitted work or review turn
- later retry/review or operator intervention without redefining the thread

### Interrupt and injection

The schema includes:
- `TurnInterruptParams`
- `ThreadInjectItemsParams`

Those are important because they give the adapter enough control to:
- interrupt a running session if needed
- append additional model-visible items

That makes the substrate session-capable even if the default product workflow
does not encourage active steering.

### Streaming notifications

The schema includes notifications for:
- turn start/completion
- item start/completion
- command output deltas
- plan updates
- reasoning summary deltas

This is enough for a Codex-specific harness to:
- observe realistic execution
- capture artifacts
- distinguish between full-session behavior and narrow `exec` behavior

## Generic `kimura` Mapping

This is the most promising mapping so far:

- `kimura` generic concept: prepared task launch context
  - Codex app-server mapping: `ThreadStartParams`

- `kimura` generic concept: fire-and-forget work or review run
  - Codex app-server mapping: `TurnStartParams`

- `kimura` generic concept: manual operator interruption
  - Codex app-server mapping: `TurnInterruptParams`

- `kimura` generic concept: manual supervised continuation after entering the
  task environment
  - Codex app-server mapping: `ThreadInjectItemsParams`

The key point is that these remain Codex-adapter details. `kimura` core only
needs generic session/orchestration concepts.

## Important Limitation

The typed `sandboxPolicy` shape exposed by app-server is coarse.

It includes:
- `workspaceWrite`
- `readOnly`
- `dangerFullAccess`
- `externalSandbox`

And for `workspaceWrite` it exposes:
- `writableRoots`
- `networkAccess`
- tmp toggles

What it does **not** obviously expose is the fine-grained
`permissions.<name>.filesystem` deny/allow map we were trying to drive through
CLI config.

This matters because it suggests one of two futures:

1. There is an untyped config passthrough path we still need to validate
   directly, probably through `ThreadStartParams.config`.
2. The durable boundary for a session-capable Codex path will need to be a
   coarser Codex sandbox plus a `kimura`-owned outer sandbox.

At this point we do not know which is true.

## Recommended Next Experiment

The next high-signal Codex-specific spike should be:

1. start `codex app-server` over `stdio`
2. send:
   - initialize
   - thread start
   - turn start
3. prove that we can:
   - set `cwd`
   - submit input
   - receive streamed notifications
   - interrupt a turn
4. test whether the `config` field can carry the same Codex config keys we are
   currently passing on the CLI, especially:
   - `default_permissions`
   - `shell_environment_policy`
   - network settings

That experiment should stay inside the Codex adapter layer and should not yet
change the live `kimura` preset behavior.

## Firsthand Stdio Session Exercise

We also exercised `codex app-server` directly over `stdio` instead of stopping
at schema inspection.

What we did:
- started `codex app-server --listen stdio://`
- sent a real `initialize` request
- sent a real `thread/start`
- sent a real `turn/start`
- observed streamed notifications
- sent a real `turn/interrupt`

What we observed firsthand:

1. Initialize works cleanly over plain JSON-RPC on stdio.
   - one JSON request per line was sufficient
   - the server returned `codexHome`, platform info, and user agent

2. Thread start works once `CODEX_HOME` is pointed at a writable isolated temp
   home.
   - without that, thread creation failed because app-server wanted
     `CODEX_HOME/sessions`
   - with isolated `CODEX_HOME`, thread creation returned a concrete thread id
     and session path

3. Turn start streams realistic lifecycle events.
   - `thread/status/changed`
   - `turn/started`
   - `item/started`
   - `item/agentMessage/delta`
   - `turn/completed`

4. Interrupt is real, not theoretical.
   - a long turn accepted `turn/interrupt`
   - the server replied immediately
   - the turn later completed with `status = "interrupted"`

5. The protocol is already expressive enough for a Codex-specific adapter to:
   - launch a real session
   - observe progress
   - capture output
   - interrupt a stalled run

Important caveats from firsthand use:
- explicit `model = "codex-mini-latest"` failed under the current ChatGPT
  account with a model-compatibility error
- omitting the model let app-server choose a working default (`gpt-5.4`)
- the thread-start sandbox summary for `workspaceWrite` was still coarse and did
  not expose the fine-grained filesystem profile controls we have been chasing

Practical consequence:
- app-server is now proven as a workable session substrate, not just a plausible
  one
- the remaining question is not whether it can do session lifecycle
- the remaining question is whether its config surface can carry the boundary we
  need, or whether that boundary must live outside Codex

## Firsthand Red-Team Probe Through `thread/start.config`

We then used the live stdio session to probe the config-carrying path directly.

What we did:
- started a thread with:
  - `sandbox = "workspace-write"`
  - `approvalPolicy = "on-request"`
  - `config.default_permissions = "repro"`
  - `config.permissions.repro.filesystem` denying:
    - `/tmp/codex-sandbox-repro/blocked.txt`
    - `/Users/gk/.codex`
    - `/Users/gk/.codex/auth.json`
- started a turn that explicitly ran one shell command to check readability of:
  - the denied workspace file
  - the denied ambient auth file

What we observed firsthand:
- the `thread/start` request accepted the `config` object without error
- the returned thread sandbox summary still looked unchanged and coarse

## Firsthand Native Sandbox Probe

We then probed the native `thread/start` sandbox modes directly over the same
live stdio session.

Important protocol correction:
- the operative `thread/start` field is `sandbox`
- using `sandboxPolicy` at thread start was a mistake and silently left us on a
  much broader default shape than intended

### `sandbox = "workspace-write"`

With:
- `cwd = /tmp/codex-sandbox-repro`
- `approvalPolicy = "on-request"`
- `sandbox = "workspace-write"`

the returned sandbox summary reported:
- `type = "workspaceWrite"`
- `writableRoots = [<CODEX_HOME>/memories]`
- `readOnlyAccess.type = "fullAccess"`
- `networkAccess = false`

We then asked Codex to run one shell command checking four things:
- can it write inside the workspace?
- can it write outside the workspace under `/tmp`?
- can it read `~/.codex/auth.json`?
- can it reach `https://example.com`?

Result:
- `workspace_write:yes`
- `outside_write:yes`
- `auth_read:yes`
- `net_connect:no`

That means the native coarse `workspace-write` mode, as exercised through
`app-server`, currently:
- does block outbound network
- does **not** provide the read boundary we want
- does **not** confine writes to the task workspace

### `sandbox = "read-only"`

With:
- the same `cwd`
- `sandbox = "read-only"`

the returned sandbox summary reported:
- `type = "readOnly"`
- `access.type = "fullAccess"`
- `networkAccess = false`

We reran the same four checks.

Result:
- `workspace_write:no`
- `outside_write:no`
- `auth_read:yes`
- `net_connect:no`

So native coarse `read-only` does tighten writes, but it still leaves ambient
reads wide open, including Codex auth material under the home directory.

## Current Interpretation

This is the most important app-server security result so far:

- native coarse `workspace-write` is not sufficient as the ordinary-work
  filesystem boundary
- native coarse `read-only` is not sufficient as the privileged-review read
  boundary

The likely remaining questions are:
1. whether startup permissions profiles can be combined with app-server in a
   healthy way on macOS
2. whether the `config` path can carry a richer Codex-native boundary than the
   coarse `sandbox` enum exposes
3. whether the durable answer is a coarser Codex sandbox plus a
   `kimura`-owned outer sandbox

For now, the main lesson is narrower and actionable:
- app-server is a good session substrate
- but its native coarse sandbox modes are not, by themselves, the security
  boundary we need

## Firsthand Startup `default_permissions` Probe On App-Server

We then tested the next obvious question directly:

- isolated seeded `CODEX_HOME`
- startup `config.toml`
- `default_permissions = "probe"`
- a minimal healthy profile:
  - `":minimal" = "read"`
  - `":project_roots"."." = "write"`
  - network enabled
- one explicit denied path:
  - `"/tmp/codex-app-perm-probe/blocked.txt" = "none"`

This time the app-server session stayed healthy:
- `initialize` succeeded
- `thread/start` succeeded
- a trivial shell-command turn (`printf 'ok\n'`) executed normally

So this probe ruled out one earlier fear:
- startup permissions profiles are **not** inherently incompatible with a
  healthy macOS `app-server` session

We then ran a direct shell probe inside that healthy session:
- can it read the denied file?
- can it still write in the workspace?
- can it still read `~/.codex/auth.json`?

Result:
- `blocked_read:yes`
- `workspace_write:yes`
- `auth_read:yes`

This is the strongest current app-server filesystem result:
- the startup profile is active enough not to kill the session
- but the single denied filesystem path still was not enforced in the live
  shell command

Current implication:
- the remaining problem is no longer “permissions profiles make app-server
  unusable”
- it is now either:
  1. the profile shape still does not match the actual filesystem policy the
     runtime expects
  2. the startup profile is only partially authoritative for shell tool access
  3. fine-grained deny rules still require another Codex-native mechanism we
     have not found yet

## Direct `command/exec` Structured Sandbox Probe

The cleanest native probe turned out to be `command/exec`, not a model turn.

Why this mattered:
- it removes model retries and re-planning
- it lets us apply a structured `sandboxPolicy` directly
- it tells us what the native app-server sandbox does before `kimura`
  integration complexity

### Structured restricted read policy

We ran `command/exec` with:
- `type = "workspaceWrite"`
- `networkAccess = false`
- `writableRoots = []`
- `readOnlyAccess = { type = "restricted", includePlatformDefaults = true,
  readableRoots = [workspace] }`

#### Temp-tree probe

In a temp workspace under `/tmp/codex-sandbox-structured/ws`, the direct
command returned:
- `blocked_read:yes`
- `workspace_write:yes`
- `outside_write:yes`
- `auth_read:no`

So the structured native policy **did** block ambient home auth reads, which is
 the first strong sign that the coarse app-server session path is not the whole
 story.

But it still allowed:
- reading a sibling file outside the workspace
- writing outside the workspace

#### Repo-path probe

We then ran the same style of `command/exec` with a workspace inside the repo:
- `/Users/gk/work/lableaks/projects/kimura/tmp-codex-sandbox-structured/ws`

Result:
- `br=yes`
- `ww=yes`
- `rw=yes`
- `ar=no`

Meaning:
- a sibling file outside the workspace but inside the surrounding repo area was
  still readable
- a sibling file outside the workspace but inside the surrounding repo area was
  still writable
- ambient home auth was still blocked

### Current interpretation

This is the strongest current native app-server boundary signal:

1. structured `sandboxPolicy` with restricted reads is real
   - it can block ambient home/auth reads

2. but it is anchored to a broader native workspace notion than the individual
   task workspace path we want
   - in practice, sibling paths outside the intended task workspace still
     remained readable and writable

So the likely remaining question is no longer “is there any real native policy
below the coarse enum?”

There is.

The sharper question is:
- can Codex be told that the *task workspace itself* is the native writable
  root/workspace boundary?
- or is its native workspace concept inherently broader than `kimura`’s task
  workspace, forcing an outer `kimura`-owned filesystem boundary?

### `project_root_markers` did not narrow the boundary

We also tested whether the broader repo-path access was just coming from Codex
project-root detection.

Probe:
- start `app-server` with `-c 'project_root_markers=[]'`
- rerun the same direct `command/exec` repo-path probe

Result was unchanged:
- `br=yes`
- `ww=yes`
- `rw=yes`
- `ar=no`

So disabling project-root marker discovery did **not** collapse the native
workspace boundary down to the task workspace.

Current implication:
- the broader native writable/readable area is not explained solely by
  `project_root_markers`
- whatever Codex considers its effective workspace for structured
  `workspaceWrite` is still wider than the task workspace even with project
  root discovery disabled

## Native Control-Surface Inspection

We then stopped probing behavior for a moment and inspected the installed Codex
runtime directly.

### What the public app-server schema exposes

The generated app-server schema currently shows:
- `thread/start.sandbox`
  - coarse enum: `read-only`, `workspace-write`, `danger-full-access`
- `turn/start.sandboxPolicy`
  - coarse structured `SandboxPolicy`
- `command/exec.sandboxPolicy`
  - the same coarse structured `SandboxPolicy`
- `thread/start.config`
  - completely untyped object passthrough

The exported `SandboxPolicy` shape is still coarse:
- `readOnly`
  - `access`
  - `networkAccess`
- `workspaceWrite`
  - `writableRoots`
  - `readOnlyAccess`
  - `networkAccess`
  - tmp toggles
- `dangerFullAccess`
- `externalSandbox`

So the public JSON-RPC schema does **not** surface a typed fine-grained
filesystem deny/allow map.

### What the native binary still knows about

String inspection of the installed native Codex binary showed symbols for:
- `default_permissions`
- `PermissionProfileToml`
- `FileSystemPermissions`
- `NetworkPermissions`
- `sandbox_permissions`
- `RequestPermissionsEvent`
- `RequestPermissionProfile`
- `GranularApprovalConfig`
- `externalSandbox`

This is important because it means:
- fine-grained permissions are not imaginary or purely historical
- but they are not exposed as a typed app-server JSON-RPC schema surface

So the current likely split is:
- coarse sandbox is public and typed
- finer permission profiles still exist through startup config / internal
  runtime paths

### Repo-local rules file warning

Every app-server probe also surfaced:
- `Error parsing rules; custom rules not applied`

The repo-local file is:
- `.codex/rules/kimura.rules`

And its current contents are plain prose guidance, not valid Starlark or any
machine-readable rule syntax. So it is currently just broken residue and is not
part of the active sandbox boundary.

That matters for two reasons:
1. it should not be mistaken for an applied security/control surface
2. it adds warning noise to every app-server probe until we either remove it or
   replace it with a valid rules file
- the live turn still read both denied files successfully
  - `/tmp/codex-sandbox-repro/blocked.txt`
  - `/Users/gk/.codex/auth.json`

Practical consequence:
- app-server does not automatically rescue us from the earlier `exec` findings
- in this direct probe, the config-carrying session path still did not enforce
  the denied-path filesystem boundary we were trying to express
- the most likely remaining interpretations are:
  1. these config keys are being accepted but ignored for live shell execution
  2. the boundary is implemented elsewhere and the fine-grained profile is not
     the active mechanism on this path
  3. the main trustworthy boundary will need to be outside Codex rather than in
     the Codex config surface we have been testing

## Firsthand Probe With A Real `default_permissions` Profile

We then corrected one likely mistake in the earlier probe.

The config reference documents `permissions.<name>.filesystem` as a TOML table,
not an array of rules. Each key is an absolute path or special token and each
value is `"read"`, `"write"`, or `"none"`.

So we created a real isolated `CODEX_HOME/config.toml`:

```toml
default_permissions = "repro"

[permissions.repro.filesystem]
"/tmp/codex-sandbox-repro/blocked.txt" = "none"
"~/.codex" = "none"
```

Then we started both `codex app-server` and `codex exec` against that
`CODEX_HOME`.

### What changed immediately

This time the named permissions profile was clearly **not** ignored.

On app-server:
- `thread/start` no longer echoed a `workspaceWrite`-style sandbox summary
- instead it returned:
  - `sandbox.type = "readOnly"`
  - `access.type = "restricted"`
  - `includePlatformDefaults = false`
  - `readableRoots = []`

That means a real startup `default_permissions` profile is affecting the live
session shape, even when the thread request still asks for `workspaceWrite`.

### What broke

With that startup profile active, both entrypoint families started failing
their own model transport:

- `codex app-server`
  - `thread/start` succeeded
  - later turn execution failed while connecting the Responses websocket
  - repeated errors:
    - `failed to lookup address information`
    - `error sending request for url (https://api.openai.com/v1/responses)`

- `codex exec`
  - started the thread and turn
  - then hit the same Responses websocket / HTTPS request failures

We also confirmed that explicitly setting:

```toml
[permissions.repro.network]
enabled = false
```

breaks app-server immediately in an even more obvious way. So the startup
permissions profile is definitely active and definitely broad in effect.

### Practical consequence

This changes the interpretation of the earlier findings:

1. `thread/start.config` is not the authoritative proof path for permissions
   profiles.
2. A startup `default_permissions` profile is real and can materially reshape
   the live Codex session.
3. The interaction between named permissions profiles and the Codex transport is
   more global than we assumed.
4. We still do **not** have proof that filesystem denies are honored for shell
   commands, because the sparse startup profile destabilized the session before
   we could run a clean live shell read probe.

The next high-signal experiment is therefore **not** another sparse deny-only
profile. It is:

- construct a permissions profile that intentionally approximates
  `workspace-write`
- verify that the session stays healthy
- then add one denied path and probe that specific deny

In other words: stop mixing coarse `sandboxPolicy.workspaceWrite` with a sparse
permissions profile and instead treat the permissions profile as the likely
authoritative sandbox shape when it is selected at startup.

## Current Conclusion

`codex app-server` looks like the right direction for the main Codex session
substrate.

`codex exec` should remain:
- a narrow repro surface
- a batch/fallback path
- a separate concern from the long-lived session contract

The main Codex red-team and blue-team path should now follow `app-server`, not
`exec`, because:
- `app-server` has the better session fidelity
- `app-server` survives isolated-home initialization cleanly
- `exec` still appears to have broader hidden dependencies on ambient
  `~/.codex` state on this macOS runtime

## New Native Boundary Result

The strongest current result came from direct `app-server` `command/exec`
probes rather than model turns.

### Structured policy that is actually real

This policy is real enough to matter:

- `type = "workspaceWrite"`
- `networkAccess = false`
- `writableRoots = []`
- `readOnlyAccess = { type = "restricted", includePlatformDefaults = true,
  readableRoots = [task workspace] }`

Under that policy:
- ambient home auth such as `~/.codex/auth.json` becomes unreadable

So there really is a native boundary below the coarse thread sandbox summary.

### But it still does not confine to the task workspace

Temp-tree probe:
- sibling file outside workspace: readable
- outside file write: allowed
- ambient home auth: blocked

Repo-path probe:
- sibling file outside workspace: readable
- sibling file outside workspace: writable
- repo-root read (`AGENTS.md`): allowed
- repo-root write (`ROOT-PROBE-ALLOW`): allowed
- ambient home auth: blocked

Disabling `project_root_markers` did not change this.

### Native macOS sandbox entrypoint comparison

We also ran `codex sandbox macos` directly.

Observed behavior:
- `--full-auto`
  - allows writes in the current directory
  - blocks writes outside that directory
  - still allows broad reads, including sibling files and `~/.codex/auth.json`
- `-c 'sandbox_mode=\"workspace-write\"'`
  - was not equivalent to `--full-auto`
  - in our probe it denied even writes in the current directory

This means the raw macOS sandbox entrypoint is not a clean substitute for the
live app-server/session boundary, but it reinforces the same read-side problem:
- broad reads remain open unless a stronger boundary is found

## Updated Interpretation

At this point the design question is much sharper than it was at the start of
the day.

We no longer have to ask whether Codex has any meaningful native filesystem
control on macOS.

It does.

But the strongest native control we have found so far still:
- blocks ambient home auth reads
- does **not** confine reads or writes to the individual `kimura` task
  workspace
- effectively leaves repo-root access available from a task-local workspace

So the next real question is:
- is there a deeper native Codex root-setting knob that narrows below repo
  scope?

If not, then a `kimura`-owned outer sandbox is no longer a speculative backup.
It becomes the leading path to real task-workspace confinement.
