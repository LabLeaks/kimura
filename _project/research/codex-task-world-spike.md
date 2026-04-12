# Codex Task World Spike

This note captures the minimal local probe of how Codex itself launches tools, because the task-world runtime must work for Codex, not just for humans in shells.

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

For Codex, task-world integration cannot rely on a one-time shell entry model alone.

The critical boundary is the harness execution boundary:
- every filesystem-touching tool exec for a task must be launched in the correct task world
- if Codex uses default per-call tool execution, the harness must provide the right task-world `cwd` or mounted view on each call
- if Codex uses a persistent PTY session, that session can also embody the task world, but this is a different mode and should not be assumed as the default
- this conclusion holds for both the top-level interactive agent and nested Codex subagents

## Product Implication

For Codex integration, the task-world design must explicitly support:
- per-call harness-routed execution
- optional persistent PTY execution
- both humans and agents working in parallel against different task worlds

This makes the launcher/harness boundary a first-class part of the task-world architecture.
