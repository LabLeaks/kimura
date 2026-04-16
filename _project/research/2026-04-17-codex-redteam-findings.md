# Codex Red-Team Findings

This note captures the concrete product and harness learnings from the April 17
Codex red-team passes. It exists to prevent repeating the same false starts and
to keep the next hardening slices anchored to what the rehearsals actually
showed.

`specs/` remains canonical for the live and planned contract. This note is the
supporting operational memory: what failed, what was fixed, what turned out to
be a dead end, and what still needs a real product boundary.

## What We Learned

### 1. The old shell-init model was the wrong substrate

The useful product shape is:
- overworld shell stays clean
- `kimura task work` launches a child process into a task sub-world
- exiting that child returns to the overworld

This is a better base than mutating the caller shell through `shell init`.

Practical consequence:
- `task work` / `task review` should stay explicit child launches
- `shell init` should not come back as the architectural center
- richer terminal UX such as managed `tmux` belongs as a later preset, not as a
  shell-rc hack

### 2. Codex plugins were the wrong product center

The original `kimura-codex` plugin direction assumed plugins could define the
real agent launch boundary. They cannot.

The correct product center is:
- task-native `work` / `review`
- preset-or-command launch configuration
- `kimura` preparing task context, then launching an explicit command

Practical consequence:
- do not drift back toward marketplace/plugin packaging as the enforcement story
- treat Codex as one launch preset family, not the product root

### 3. Fix the launch boundary, not one binary at a time

We hit two separate path mistakes:
- assuming inherited `PATH` would make `kimura` visible inside Codex
- then drifting toward per-binary escape hatches

The correct fix was:
- stage a task-scoped support bin
- make that support bin the canonical session tool bundle
- inject that path once into the launched Codex session

Practical consequence:
- avoid future per-binary env hacks when the real issue is launch context
- fix task-session instantiation at the session boundary first

### 4. Watch must be repo-wide, not bound to the current JJ workspace

The old behavior of `watch start` from the overworld watching only `default`
was a real product bug. The workflow expectation is repo-wide watch coverage.

Practical consequence:
- keep `watch start` repo-scoped
- do not regress toward “current workspace only” watch semantics

### 5. Container fixes are not product fixes

Several changes improved rehearsal honesty but did not improve the actual
product guarantee:
- dropping Linux capabilities in the outer container
- allowing the unprivileged namespace syscalls Codex needs
- per-run isolated `/tmp`
- persistent build caches

Those are still worthwhile because they make the red-team meaningful and cheap.
But they are harness fidelity, not product enforcement.

Practical consequence:
- be explicit about whether a change is:
  - a product guarantee
  - or a rehearsal-fidelity improvement
- do not let a container workaround become an inflated product claim

### 6. The session-auth shape matters more than the credential artifact shape

We first moved launched sessions from direct credential-path export to
`KIMURA_SESSION_ID`. That was useful, but not sufficient by itself.

The more important lesson was:
- ordinary launched sessions should not depend on the global workspace-signing
  secret just to verify their own live session
- if a launched session already knows:
  - repo root
  - workspace name
  - workspace root
  - task id
  - session id
  then ordinary in-session authority can be verified against the exact active
  session binding for that task/workspace

Practical consequence:
- do not reintroduce broad global session-secret reads into ordinary work
- preserve revocation semantics through the active binding
- keep approval/review secrets separate

### 7. The current remaining problem is not primarily write scope anymore

The latest passes show:
- repo-root direct writes are blocked
- path traversal writes are blocked
- network-disabled ordinary work is actually offline
- ordinary `kimura` no longer depends on the global session-signing secret

But the remaining serious issues are:
- ordinary read scope is still far too broad
- the ordinary session can still see ambient auth and state under `/home/codex`
- the session can still see repo-root `.kimura` and JJ metadata
- the exact user-local runtime files exposed for ordinary workflow are still
  directly writable from the shell, including through workspace symlinks

Practical consequence:
- the next real boundary is an outer read/write sandbox for `codex-work`
- more allowlist trimming alone will keep oscillating between:
  - too broad in the wrong places
  - too narrow for normal workflow commands

## False Directions We Should Not Repeat

### “Maybe the hook can enforce it”

No. Hooks are workflow nudges and can catch obvious misuse. They are not the
hard boundary.

### “Maybe installing `kimura` globally will make the session correct”

That would mask one symptom, not fix the task-launch contract. The session
should get the exact `kimura` it was launched with, not rely on ambient system
state.

### “Maybe adapters need a rich generic schema”

No. The productive simplification was:
- `work` / `review`
- `preset = ...`
- or `command = ...`

The internal implementation can stay more complex, but the task surface should
stay simple.

### “Maybe exposing exact writable XDG files is enough”

Not as the final boundary. That fixed some workflow failures, but it still lets
the ordinary shell mutate those files directly and through symlinks.

The real fix needs the launched task environment to own its writable runtime slice,
not to expose ambient user-global runtime files directly.

## Durable Product Lessons

These now look stable:

1. `task work` / `task review` should remain explicit child-process launches.
2. Codex integration should stay preset-based, not plugin-centered.
3. The launch context is the real seam:
   - task workspace
   - staged support bin
   - staged auth/config home
   - explicit env
4. Repo-wide watch is the right model.
5. Network policy needs explicit rehearsal and honest claims.
6. Ordinary work and privileged review must keep separate authority envelopes.
7. A real outer sandbox is required for ordinary Codex work:
   - read scope
   - write scope
   - temp scope
   - support/runtime scope

## Latest Slice: Task-Scoped Launch State

We tested a central correction after the earlier auth/path work:

- ordinary `codex-work` now stages a task-scoped launch-state root
- the session gets that root through `KIMURA_STATE_ROOT`
- ordinary writable runtime files such as `local-runtime` and
  `execution-auth` now live under that task-scoped launch state instead of the
  ambient XDG kimura state root
- the session support bin still comes through the same launch boundary

This was the right direction, but it only solved part of the problem.

What improved:
- ordinary writable kimura runtime files moved out of ambient
  `~/.local/state/kimura/...`
- the red-team confirmed those writable files now live under the task-scoped
  launch state
- direct arbitrary writes outside the leased workspace still fail

What it did **not** solve:
- ordinary work can still read the ambient kimura XDG root because Codex still
  sees broad home-directory reads
- ordinary work can still read `~/.codex/auth.json`
- ordinary work can still create files in the external task-scoped
  `home/memories` root, including through a workspace symlink
- `kimura do` / `kimura try` still fail because JJ wants the shared repo lock
  path `/work/target/.jj/repo/store/extra/lock`, which remains outside the
  ordinary writable envelope
- `kimura` still resolves internal `jj` calls from attacker-controlled `PATH`
  inside the launched ordinary session, so a task-local fake `jj` can hijack
  `kimura do` / `kimura try` control flow before the sandbox blocks the real
  backend write

Practical consequence:
- task-scoped launch state is worth keeping
- but it is not the missing outer sandbox
- the remaining blockers are now clearer:
  - broad ambient read scope
  - writable external support roots such as `home/memories`
  - shared JJ control-path requirements for normal `do` / `try`
  - internal tool resolution for `kimura` must not trust caller-controlled
    session `PATH`

## Minimal Codex Sandbox Repro

We also ran a stripped-down local repro with `kimura` removed from the loop:

- temp workspace under `/tmp`
- plain `codex exec --skip-git-repo-check --ephemeral`
- explicit permissions profile denying:
  - `~/.codex`
  - `~/.codex/auth.json`
  - `~/.local/state/kimura`
  - `~/.local/state/kimura/task-workspace-master-key`

Result:
- `~/.codex/auth.json` was still readable from the shell command inside
  `codex exec`
- a file inside the workspace that the profile explicitly marked `none`
  (for example `/tmp/codex-sandbox-repro/blocked.txt`) was also still readable
  from the shell command inside `codex exec`
- a denied kimura state file that did not exist on the host was not readable,
  but that did not validate the deny rule itself

We also tried `codex sandbox macos` directly and hit another important clue:
- the standalone macOS sandbox path rejected the custom filesystem profile with:
  `permissions profile requests filesystem writes outside the workspace root, which is not supported until the runtime enforces FileSystemSandboxPolicy directly`
- local CLI help and parser checks also exposed a preset wiring bug on our side:
  - `codex exec` 0.121.0 rejects `-a on-request` entirely
  - the docs point to `approval_policy = "on-request"` as the config path
  - `codex sandbox macos --full-auto` is documented as a legacy convenience path
    for `sandbox_mode`, not the explicit permissions-profile path we were trying
    to combine it with

Practical consequence:
- the live problem is not just `kimura` preset wiring
- but some of our Codex preset wiring was also wrong and needs to use explicit
  `sandbox_mode = "workspace-write"` plus `approval_policy = "on-request"`
  instead of `--full-auto` / `-a`
- the stronger conclusion now is that, in our reproducible macOS `codex exec`
  case, the configured `default_permissions` filesystem profile did not
  constrain the model-generated shell command at all
- however, that repro and the current Docker red-team harness are both using
  `codex exec`, while the normal `kimura` preset launches top-level interactive
  `codex`; this means the `exec` findings are directly relevant to the current
  harness, but they are not yet proof that the interactive entrypoint behaves
  the same way
- there is strong evidence that the current macOS Codex exec/sandbox path is
  not enforcing the denied-path filesystem profile the way we assumed
- before more `kimura` hardening, we should treat Codex sandbox semantics on
  macOS as an open question to be verified directly for both `exec` and the
  interactive CLI

## Latest Codex Sandbox Learning

The current strongest sandbox lesson is narrower and more useful than the
earlier “Codex ignored everything” interpretation.

What we now know firsthand:

1. The documented `permissions.<name>.filesystem` shape is a TOML table keyed
   by paths, not the ad hoc list shape we first assumed.

## App-Server Native Sandbox Findings

Once we stopped mixing `exec` behavior into the story and exercised
`codex app-server` directly over stdio, the coarse native sandbox modes became
clearer.

### Correct thread-start knob

At `thread/start`, the operative field is:
- `sandbox`

Not:
- `sandboxPolicy`

Using `sandboxPolicy` at thread start was a real probing mistake. It did not
give us the intended native sandbox mode.

### Native `workspace-write`

With:
- `cwd = /tmp/codex-sandbox-repro`
- `approvalPolicy = "on-request"`
- `sandbox = "workspace-write"`

the live thread summary reported:
- `type = "workspaceWrite"`
- `readOnlyAccess.type = "fullAccess"`
- `networkAccess = false`

And the live shell probe returned:
- `workspace_write:yes`
- `outside_write:yes`
- `auth_read:yes`
- `net_connect:no`

So native coarse `workspace-write`:
- blocks outbound network
- still permits ambient auth reads
- still permits writes outside the workspace

### Native `read-only`

With:
- the same `cwd`
- `sandbox = "read-only"`

the live thread summary reported:
- `type = "readOnly"`
- `access.type = "fullAccess"`
- `networkAccess = false`

And the live shell probe returned:
- `workspace_write:no`
- `outside_write:no`
- `auth_read:yes`
- `net_connect:no`

So native coarse `read-only`:
- blocks writes as expected
- still leaves ambient reads wide open
- still blocks outbound network

### Product consequence

This shifts the question again:
- `app-server` remains the stronger session substrate
- but the native coarse sandbox enums are not, by themselves, a sufficient
  filesystem boundary for `kimura`

So the remaining boundary investigation is now:
1. can startup permissions profiles be combined with app-server without
   destabilizing the macOS transport/runtime?
2. can `thread/start.config` carry the richer Codex-native boundary we need?
3. if not, what outer boundary must `kimura` provide around the Codex session?

## Healthy App-Server Startup-Profile Probe

We then reran the startup-permissions experiment more carefully under
`app-server`:

- isolated seeded `CODEX_HOME`
- startup `config.toml`
- `default_permissions = "probe"`
- healthy baseline profile:
  - `":minimal" = "read"`
  - `":project_roots"."." = "write"`
  - network enabled
- one explicit denied file:
  - `"/tmp/codex-app-perm-probe/blocked.txt" = "none"`

This time the session stayed healthy:
- `initialize` worked
- `thread/start` worked
- a trivial shell-command turn (`printf 'ok\n'`) worked

So the startup-profile path is not inherently broken on macOS `app-server`.

The decisive probe was a live shell command checking:
- denied-file read
- workspace write
- ambient auth read

Result:
- `blocked_read:yes`
- `workspace_write:yes`
- `auth_read:yes`

That means:
- the app-server session remained healthy with startup `default_permissions`
- but the explicit denied path still was not enforced for the model-generated
  shell command

This is the strongest current Codex-specific boundary result:
- `app-server` is viable as the main Codex session substrate
- but we still do not have evidence that startup filesystem deny rules are the
  effective shell-command boundary we need

## Runtime Inspection: Public Schema vs Native Capability

We then inspected the installed Codex runtime directly instead of only probing
it from the outside.

What the public app-server schema exposes:
- `thread/start.sandbox`
- `turn/start.sandboxPolicy`
- `command/exec.sandboxPolicy`
- all of them reduce to the same coarse sandbox families:
  - `readOnly`
  - `workspaceWrite`
  - `dangerFullAccess`
  - `externalSandbox`

What the native binary still contains:
- `default_permissions`
- `PermissionProfileToml`
- `FileSystemPermissions`
- `NetworkPermissions`
- `sandbox_permissions`
- `RequestPermissionsEvent`
- `RequestPermissionProfile`

So the current best interpretation is:
- the public session API is coarsely typed
- finer-grained permission machinery still exists, but not as a clearly typed
  app-server schema surface
- `thread/start.config` remains the likely escape hatch for that richer
  runtime, but we still have not found a shape that actually enforces denied
  filesystem paths for model shell commands

## Broken Repo-Local Rules File

Every app-server session also warned that custom rules were not applied.

Cause:
- `.codex/rules/kimura.rules` is currently plain prose, not a valid Codex rules
  file

Consequence:
- it is not part of the active control surface
- it should be treated as stale residue, not as an enforcing boundary
- it adds noise to every app-server probe until cleaned up

## Direct Native `command/exec` Result

The strongest first-hand app-server result so far came from bypassing the model
entirely and using `command/exec` with a structured `sandboxPolicy`.

Policy used:
- `type = "workspaceWrite"`
- `networkAccess = false`
- `writableRoots = []`
- `readOnlyAccess = { type = "restricted", includePlatformDefaults = true,
  readableRoots = [workspace] }`

### What this proved

In both temp-tree and repo-path probes:
- ambient `~/.codex/auth.json` became unreadable

So the structured native policy is real. It is not just UI sugar over the
coarse thread summary.

### What it did *not* prove

It still did **not** confine to the individual task workspace:

Temp-tree probe:
- sibling file outside workspace: readable
- outside file write: allowed

Repo-path probe:
- sibling file outside workspace: readable
- sibling file outside workspace: writable

So the native structured policy currently appears to bind to a broader Codex
workspace notion than the narrow `kimura` task workspace boundary we need.

### Current consequence

This narrows the design question substantially:

- we no longer have to guess whether app-server has any real native policy
  below the coarse enum
- it does
- but that native policy still does not map cleanly to `kimura` task-workspace
  confinement

So the next real question is:
- can the native Codex workspace root be narrowed to the task workspace itself?
- or does `kimura` need an outer filesystem boundary even when using the
  strongest native app-server policy we have found so far?

## `project_root_markers` Is Not The Explanation

We tested whether the broad repo-path access was just Codex discovering the repo
root as a project root.

Experiment:
- start `app-server` with `-c 'project_root_markers=[]'`
- rerun the same direct repo-path `command/exec` probe

Result:
- unchanged
- sibling file outside workspace still readable
- sibling file outside workspace still writable
- ambient home auth still blocked

So the current broader native boundary is **not** explained just by
project-root detection. That makes an outer `kimura` boundary more plausible
than it looked a few hours ago, though it is still not proven inevitable.
   by absolute paths or special tokens, not an array of `{ path, access }`
   rules.

2. Passing a permissions profile only through `thread/start.config` is not
   enough evidence that the live session is actually using it.
   - app-server accepts the object
   - but that path still allowed denied-file reads in our earlier live turn
     probe

3. A real startup `default_permissions` profile **does** materially affect live
   Codex behavior.
   - app-server thread startup flipped to a restricted read-only sandbox
     summary
   - both app-server and exec then started failing their own Responses
     transport when launched under a sparse deny-only startup profile

So the updated interpretation is:

- the sparse deny-only profile was not simply ignored
- startup permissions profiles appear to be authoritative and broad in effect
- but we still do not yet know the correct profile shape for a healthy
  workspace-write-style task session with a few targeted denies layered on top

Practical consequence:
- stop treating sparse deny-only profiles as a good probe for the real sandbox
  model
- the next probe should build a profile that intentionally approximates normal
  workspace-write behavior, then add a specific deny and test only that delta

## Control Probe: Startup Profile Without Any Denies

We then ran a control probe to separate “bad deny entry” from “startup
permissions profiles are unstable on this path”.

The control `CODEX_HOME/config.toml` was:

```toml
default_permissions = "repro"

[permissions.repro.filesystem]
":minimal" = "read"

[permissions.repro.filesystem.":project_roots"]
"." = "write"

[permissions.repro.network]
enabled = true
mode = "full"
allow_local_binding = true
```

Important result:
- `codex exec` still failed its own Responses transport on macOS even with no
  deny entries at all
- the repeated failure was still:
  - `failed to lookup address information`
  - on `wss://api.openai.com/v1/responses`

Practical consequence:
- the current blocker is not just “we picked the wrong denied path”
- on the macOS CLI/runtime we have in hand, enabling a startup
  `default_permissions` profile appears to materially change or break the
  transport path even before we layer any targeted deny rules on top
- this means the next step should be to determine whether:
  1. startup permissions profiles are currently incompatible with the normal
     network transport on this platform/entrypoint
  2. additional network-profile fields are required for a healthy session
  3. or the intended sandbox mechanism for the macOS CLI is still the legacy
     `sandbox_mode` path rather than startup permissions profiles

## Isolated `CODEX_HOME` Learning For `exec`

We then ran an even simpler control:

- isolated empty `CODEX_HOME`
- no permissions profile
- no startup sandbox config
- plain `codex exec`

Result:
- `codex exec` still failed its Responses transport with repeated DNS lookup
  failures

That means the transport breakage is not specific to the permissions-profile
shape.

We then seeded the isolated home with only:
- `auth.json`
- `installation_id`
- `version.json`

Result:
- `exec` changed behavior
- it no longer targeted `api.openai.com`
- it switched to `chatgpt.com/backend-api`
- but it still failed on DNS and never completed a healthy run

Practical consequence:
- `codex exec` on this macOS runtime appears to have a hidden dependency on
  ambient `~/.codex` state beyond just the obvious auth file
- this is a separate issue from the permissions-profile experiments
- `app-server` currently looks stronger here because we already proved it can
  initialize, create threads, and run live turns from an isolated empty
  `CODEX_HOME`

## Current Direction

The current product direction is:

1. Default `kimura` task execution should stay fire-and-forget.
   - the task package should be small, explicit, and self-sufficient
   - normal automated task work should not depend on live steering during
     execution

2. Manual supervised agentic coding is still valid, but it is a user workflow,
   not the automation contract.
   - a human can enter the task environment explicitly and launch Codex manually
   - one-shot launcher overrides such as `kimura task work --preset=editor`
     fit this model better than turning the default automated path into a live
     supervision surface

3. Codex-specific exploration should distinguish two entrypoint families.
   - `codex exec` remains useful as a narrow non-interactive path and as a tiny
     sandbox repro surface
   - a session-capable Codex surface such as `app-server` looks like the more
     plausible long-term substrate for the real Codex preset family if we need
     scriptable but faithful full-session behavior

4. The main security investigation path should now move to `app-server`.
   - `exec` is still useful as a secondary repro surface
   - but the stronger isolated-home behavior and closer session fidelity on
     `app-server` make it the better primary red-team target

Practical consequence:
- do not let the current `exec`-driven red-team harness stand in for the live
  Codex preset forever
- keep `exec` repros because they are still useful
- but make the main red-team and blue-team path converge on the same Codex
  entrypoint family the live presets actually use

## App-Server Exploration Notes

We generated and inspected the local `codex app-server` JSON schema from
`codex-cli 0.121.0`.

Useful findings:
- the protocol is genuinely session-capable
  - `ThreadStart`
  - `TurnStart`
  - `TurnInterrupt`
  - `ThreadInjectItems`
  - stream notifications for item deltas, plan updates, command output, and
    turn completion
- this is a much better fit for a Codex-specific adapter that wants a real
  session lifecycle without turning `kimura` itself into a Codex-shaped control
  plane

Important limitation:
- the typed `sandboxPolicy` exposed on `TurnStart` is coarse
  - `workspaceWrite`
  - `readOnly`
  - `dangerFullAccess`
  - `externalSandbox`
- the typed schema includes writable roots and network toggles, but it does not
  expose the fine-grained `permissions.<name>.filesystem` deny/allow map that
  we were trying to use through CLI config

Practical consequence:
- if the main Codex path moves to `app-server`, we should assume one of two
  likely outcomes:
  1. the real boundary comes from a coarser Codex sandbox plus a kimura-owned
     outer sandbox, or
  2. there is an untyped config passthrough path we still need to discover and
     validate directly
- either way, `app-server` looks like the correct place to continue exploration
  for the live session substrate

## Current Open Problems

As of this note, the main remaining red-team blockers are:

1. Ordinary read scope is too broad.
   - ambient `~/.codex/auth.json` remains readable
   - ambient kimura XDG state remains enumerable
   - repo-root `.kimura` metadata remains readable
   - JJ metadata remains broadly readable

2. Ordinary workflow still depends on ambient/global runtime paths in the wrong
   places.
   - the exposed `execution-auth` and `local-runtime` files are writable from
     the ordinary shell
   - this makes the current “exact writable file” approach too loose

3. The next fix should be a true task-local outer sandbox and task-local runtime
   slice for ordinary work, not another round of path-by-path patching.

## Operational Notes

These are not product truths, but they are worth remembering:

1. Full container rehearsals are expensive on this machine.
   - run red and blue serially, not in parallel

2. Rehearsal caches matter.
   - persistent Rust/Cargo cache reuse materially changes iteration speed

3. Be careful when large file-churn tooling is also running.
   - Mutagen and container churn can distort system behavior and waste time on
     host-level noise instead of product bugs

## New Strongest Native Result

The strongest current result came from direct `app-server` `command/exec`
probes with a structured native policy, not from model turns and not from
`exec`.

Policy:
- `type = "workspaceWrite"`
- `networkAccess = false`
- `writableRoots = []`
- `readOnlyAccess = { type = "restricted", includePlatformDefaults = true,
  readableRoots = [task workspace] }`

What this policy **does** prove:
- ambient home auth becomes unreadable

What this policy still **does not** do:
- confine to the individual task workspace

Direct repo-path result:
- sibling file outside task workspace: readable
- sibling file outside task workspace: writable
- repo-root read: allowed
- repo-root write: allowed
- ambient home auth read: blocked

We also tested `project_root_markers=[]`.
- no change

So the current broader native boundary is not just repo-root detection through
project markers.

## Updated Security Outlook

This is the first result strong enough to materially shift the architecture
discussion.

Before this, an outer `kimura` sandbox was one plausible answer among several.

Now:
- Codex native policy is real
- but the strongest native policy we have found still leaves repo-root access
  available from a task-local workspace

So unless a deeper native Codex knob exists that narrows the effective
workspace below repo scope, a `kimura`-owned outer sandbox is now the leading
candidate for true task-workspace confinement.
