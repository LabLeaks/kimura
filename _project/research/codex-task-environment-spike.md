# Codex Task Environment Spike

This note captures the minimal local probe of how Codex itself launches tools, because the task-environment runtime must work for Codex, not just for humans in shells.

## Why This Matters

The product requirement is that agents must also be "in the task".

That means we cannot assume:
- a human-style interactive shell
- direct parent/child process inheritance from one persistent shell
- that setting up task context once is enough for all later tool calls

We need to understand the actual execution boundary for this harness.

## Minimal Probe

The probe was run inside this Codex environment.

Observed facts from repeated plain tool invocations:
- each `exec_command` probe ran with the requested `cwd`
- repeated probes had different `pid`s
- repeated probes had the same `ppid`
- each probe had `sid == pid` and `pgid == pid`

That implies the default execution path is:
- fresh harness-launched process per tool call
- not one long-lived inherited shell session

The same probe was then repeated from a nested Codex subagent launched from this interactive session.

Observed facts from the subagent probe:
- repeated probes again had different `pid`s
- repeated probes again had the same `ppid`
- each probe again had `sid == pid` and `pgid == pid`
- the subagent also exposed Codex harness markers such as `CODEX_CI`, `CODEX_SANDBOX`, and its own `CODEX_THREAD_ID`

That means the subagent path matches the parent interactive path for this question:
- nested Codex agents also use fresh harness-launched processes per tool call by default
- they do not get a hidden persistent inherited shell session for ordinary tool execution

Observed environment markers:
- `CODEX_CI=1`
- `CODEX_SANDBOX=seatbelt`
- `CODEX_THREAD_ID=...`

These confirm that tool execution is happening inside a Codex-managed harness context.

## PTY Follow-On

A separate PTY shell probe also succeeded.

Inside that PTY session:
- `pwd` started in the requested workdir
- `cd /tmp` changed the shell state
- later commands in the same PTY session observed the changed directory

So Codex supports two relevant execution shapes:

1. default tool execution
- fresh process per call
- harness-selected `cwd`

2. persistent PTY session
- stateful shell session
- session-local `cwd` can persist across commands

## Current Conclusion

For Codex, task-environment integration cannot rely on a one-time shell entry model alone.

The critical boundary is the harness execution boundary:
- every filesystem-touching tool exec for a task must be launched in the correct task environment
- if Codex uses default per-call tool execution, the harness must provide the right task-environment `cwd` or mounted view on each call
- if Codex uses a persistent PTY session, that session can also embody the task environment, but this is a different mode and should not be assumed as the default
- this conclusion holds for both the top-level interactive agent and nested Codex subagents

## Product Implication

For Codex integration, the task-environment design must explicitly support:
- per-call harness-routed execution
- optional persistent PTY execution
- both humans and agents working in parallel against different task environments

This makes the launcher/harness boundary a first-class part of the task-environment architecture.

## Current Validation Result

The current session-backed `codex-work` path now validates a narrower but important
piece of the policy model:

- named repo-defined task-environment policies can reach the real Codex session
  launch path, not just config parsing
- those policies can carry explicit side-surface path grants in addition to
  capability-class names
- the current launch path correctly resolves both repo-relative side surfaces
  and absolute external-machine side surfaces into the generated sandbox profile

What this proves today:
- repo-local task surfaces such as a DerivedData-like folder can be granted
  explicitly
- machine-level external folders such as simulator-log-like paths can also be
  granted explicitly
- the current Codex session path can embody those grants without inventing a
  separate Codex-only policy mechanism

What this still does not prove:
- a full Xcode-heavy workflow
- actual tool correctness against those granted paths
- whether the current capability-class vocabulary is complete enough for all
  same-machine build/debug cases

So the current conclusion is stronger than "policy references are dead strings",
but still short of "the host-tooling task-environment story is finished."

## Side-Surface I/O Follow-On

The next probe has now been executed too.

This probe used the real generated macOS seatbelt profile from the current
session-backed `codex-work` launch path, then ran a fake Codex app-server under
 that profile and attempted actual reads and writes against:

- a repo-relative read-only side surface
- a repo-relative writable side surface
- an external-machine read-only side surface
- an external-machine writable side surface
- ungranted external paths

The real outside-sandbox result was:

- granted repo-relative read-only path: readable
- granted repo-relative read-only path: not writable
- granted repo-relative writable path: writable
- granted external read-only path: readable
- granted external read-only path: not writable
- granted external writable path: writable
- ungranted external paths: not readable and not writable

That means the current task-environment launch seam now has a meaningful
filesystem-behavior validation result, not just profile-shape validation:

- explicit side-surface grants are enforced at I/O time under the real generated
  seatbelt profile
- repo-relative and external absolute paths both work in the same policy
- read-only versus writable grants behave distinctly

This is still not the same thing as proving a real Xcode or simulator workflow,
but it does prove the current path-grant mechanism is capable of expressing and
enforcing the kind of side-surface contract that those workflows would need.

## Local Toolchain Follow-On

The next probe validated a narrower host-tooling case against the same current
session-backed task-environment path.

Using the real generated macOS seatbelt profile from the current `codex-work`
launch path, and granting the following read-only toolchain surfaces:

- `/Applications/Xcode.app`
- `/Library/Developer`
- `$HOME/Library/Developer`

the outside-sandbox probe successfully ran:

- `xcodebuild -version`
- `xcrun simctl list devicetypes`

under the captured task-environment profile.

What that proves:
- the current filesystem-policy seam is already capable of supporting at least
  some real local-toolchain workflows, not just synthetic file I/O probes
- the current policy model can express the Xcode-side read scope needed for
  CLI-level tool discovery and simulator enumeration

What it still does not prove:
- writable local-toolchain workflows such as real builds into DerivedData
- simulator boot, app install, or device-state mutation
- GUI app launching
- whether local-toolchain allowlisting should become a separate execution-policy
  layer or remain mostly a filesystem-policy question plus narrow preset rules

## Write-Heavy Local Toolchain Follow-On

The next probe validated a more generic write-heavy host-tooling case.

Using the real generated macOS seatbelt profile from the current `codex-work`
launch path, and granting:

- read-only toolchain roots:
  - `/Applications/Xcode.app`
  - `/Library/Developer`
  - `$HOME/Library/Developer`
- writable side surfaces for:
  - a repo-relative build-output folder
  - an external-machine build-output folder
  - an external-machine scratch or temp folder

the outside-sandbox probe successfully ran a real compiler command:

- `clang -c probe.c -o <granted output>`

and verified:

- compile to a granted repo-relative output folder: succeeded
- compile to a granted external output folder: succeeded
- compile to an ungranted external output folder: failed

What this adds to the evidence:
- the current task-environment path-grant model supports not just read-only
  local-toolchain inspection but also real tool-driven file creation
- side-surface policy can route write-heavy host-tool outputs to explicit
  granted locations
- at least on macOS, some apparently generic toolchain commands still imply
  extra Xcode-side read roots, so the policy model must be able to express
  those prerequisite reads alongside output writes

This is still not the same thing as proving a full build system, IDE, or app
launch workflow, but it does validate that the current filesystem-policy seam is
already strong enough for a real write-heavy local-toolchain operation.

## Executable-Surface Follow-On

The next probe checked the remaining open question directly:

- does the current task-environment profile already constrain which host
  executables may launch, or does it only constrain filesystem access?

Using the real generated macOS seatbelt profile from the current `codex-work`
launch path, the outside-sandbox probe successfully ran an arbitrary host
executable:

- `/bin/sh -c 'printf arbitrary-exec-ok'`

under a task-environment policy that only described filesystem surfaces.

What this proves:
- the current task-environment model is a filesystem and network authority
  boundary, not an executable allowlist

## Local Rehearsal Follow-On

The next follow-on used the real session-backed local blue-team rehearsal path
rather than an outside-sandbox synthetic probe.

The first successful local host-tooling rehearsal used a task-scoped temp root
and explicit writable side surfaces for:

- a repo-relative build-output folder
- an external-machine build-output folder
- a task-scoped host scratch folder

That run completed the actual `codex-work-networked` task flow end to end, but
`cc` still emitted non-fatal Xcode cache warnings against the host Darwin temp
surface:

- `cc: error: couldn't create cache file '/var/folders/.../xcrun_db-...'`

A direct follow-on showed that exporting `TMPDIR` alone was not enough under the
captured macOS seatbelt profile. The effective missing side surface was the
Darwin user temp directory returned by:

- `getconf DARWIN_USER_TEMP_DIR`

After granting that Darwin temp path as an explicit writable side surface in the
local rehearsal policy, the same live blue-team run completed cleanly:

- exit code `0`
- required workspace edits persisted after `kimura done`
- required object outputs were produced
- the prior `xcrun_db` and `DVTFilePathFSEvents` warnings disappeared from the
  live `task-work.txt`

What this adds to the evidence:
- some real macOS local-toolchain workflows need host OS temp/cache surfaces
  that are not captured by task-scoped `TMPDIR` alone
- the current task-environment model can still accommodate that cleanly through
  explicit side-surface policy, without introducing a separate execution-policy
  layer
- this is validated for the local rehearsal path, but not yet promoted as a
  general default task-environment contract

Follow-on implementation note:
- the local rehearsal no longer carries that Darwin temp path as an ad hoc
  explicit path grant; the reusable session-path capability class is now
  `host-os-temp`, which maps to the platform-owned user temp roots the current
  host toolchain requires
- arbitrary host executables can still launch under the captured profile so long
  as the underlying filesystem access they need is available
- if `kimura` eventually needs "only these apps or tools may run" semantics,
  that will require a distinct execution-policy layer or another explicit
  command-boundary control, not just more path grants

So the current evidence now supports a cleaner design split:
- filesystem policy is already real and valuable
- execution policy would be additive, not a capability we already have

## Local Rehearsal Comparison

To decide whether `host-os-temp` should become ambient or stay explicit, the
next follow-on added a second same-machine blue-team rehearsal mode that uses
ordinary host CLI tooling and explicit side-surface outputs without the Apple
toolchain path:

- mode: `blueteam-local-cli-artifacts`
- policy: `same-machine-cli`
- capability classes:
  - `task-metadata`
  - `task-topology`
  - `task-runtime`
  - `repo-vcs-runtime`
- notably omitted:
  - `host-os-temp`

That live run completed cleanly under the same session-backed `codex-work`
launch shape:

- exit code `0`
- `archive-source.txt` updated in the leased workspace
- `WORK_TARGET.md` gained the expected `Blue Team Result` section
- both required tar artifacts were written to explicit side-surface folders:
  - `host-tooling/build-output/archive-source.tar`
  - `host-tooling/external-output/archive-source.tar`
- archive membership and extracted content matched the updated source file

What this comparison adds:
- `host-os-temp` is not required for ordinary same-machine host CLI work in
  general
- it solves a narrower macOS local-toolchain problem, specifically the
  Darwin/Xcode temp/cache behavior observed in the compiler-based rehearsal
- the stronger current read is:
  - keep `host-os-temp` as an explicit task-environment capability
  - include it in named repo policies only when a task actually needs that host
    toolchain behavior

So the evidence now supports `host-os-temp` as an opt-in opening capability,
not as a baseline requirement for all same-machine work.

## Small Local Dogfood Matrix

The next follow-on used three real same-machine blue-team rehearsal modes under
the live session-backed `codex-work` path to see whether the current
capabilities cluster around a couple of reusable policies:

1. `blueteam-local-toolchain`
   - policy: `same-machine-work`
   - capabilities:
     - `task-metadata`
     - `task-topology`
     - `task-runtime`
     - `repo-vcs-runtime`
     - `host-toolchain`
     - `host-os-temp`
   - explicit read roots:
     - `/Applications/Xcode.app`
     - `/Library/Developer`
     - `~/Library/Developer`
   - result:
     - exit `0`
     - workspace edits persisted
     - object outputs written successfully
     - macOS toolchain temp/cache friction disappeared only after adding
       `host-os-temp`

2. `blueteam-local-cli-artifacts`
   - policy: `same-machine-cli`
   - capabilities:
     - `task-metadata`
     - `task-topology`
     - `task-runtime`
     - `repo-vcs-runtime`
   - explicit read roots:
     - none
   - result:
     - exit `0`
     - workspace edit persisted
     - tar artifacts written successfully
     - no `host-os-temp` needed

3. `blueteam-local-readonly-input`
   - policy: `same-machine-readback`
   - capabilities:
     - `task-metadata`
     - `task-topology`
     - `task-runtime`
     - `repo-vcs-runtime`
   - explicit read roots:
     - task-scoped host readonly input folder
   - result:
     - exit `0`
     - `SUMMARY.md` created in the leased workspace
     - filtered findings outputs written successfully
     - no `host-os-temp` needed

What this matrix suggests right now:
- there is a real reusable same-machine base:
  - `task-metadata`
  - `task-topology`
  - `task-runtime`
  - `repo-vcs-runtime`
- extra opening pressure comes from a small number of additive needs:
  - explicit host readonly inputs
  - explicit writable side-surface outputs
  - host toolchain read roots
  - host OS temp/cache roots
- `host-os-temp` still looks like the narrow outlier:
  - important for some macOS compiler/Xcode-style workflows
  - unnecessary for the two more generic host CLI and readback workflows

So the best current product read is:
- keep `host-os-temp` explicit
- keep building named repo policies from a small same-machine base plus
  additive capabilities/read roots
- do not make `host-os-temp` ambient just because one toolchain-heavy path
  requires it
