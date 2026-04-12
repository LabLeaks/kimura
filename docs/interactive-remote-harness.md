# kimura Interactive Remote Harness

## Purpose

This harness is the phase-1 operational substrate for authoritative `Stop`-hook rehearsal.

It exists because:
- `Stop` is a turn-bound behavior
- `codex exec` is not the right final oracle for interactive turn lifecycle
- `subagent-signals` established the correct pattern for turn-bound Codex validation:
  - launch a real `codex app-server`
  - run the interactive client through `codex --remote ...`
  - add websocket proxy capture only when we need durable turn/session evidence

So the first honest `kimura` rehearsal path is:
- real remote app-server
- real interactive Codex client
- repo-local plugin/hook wiring in the target testbed repo

## Current scope

Phase 1 provides:
- a launcher for `codex app-server --listen ...`
- durable local session records under `.tmp/kimura-remote-harness/`
- an exact `codex --enable codex_hooks --remote ... -C <repo>` command to run
- status and stop commands for the harness session

Phase 1 does **not** yet provide:
- websocket proxy capture
- turn-id recording
- automatic hook-event inspection

Those are explicit phase-2 additions if we need stronger evidence than repo diff plus hook outcome.

## Commands

Start a harness session from the target repo:

```bash
mise exec -- python3 ./scripts/interactive_remote_harness.py \
  --repo /path/to/kimura-testbed \
  start
```

The launcher prints:
- the session id
- the websocket listener URL
- the app-server pid
- the log path
- the exact interactive remote Codex command to run next

Check session status:

```bash
mise exec -- python3 ./scripts/interactive_remote_harness.py \
  --repo /path/to/kimura-testbed \
  status
```

Stop one session:

```bash
mise exec -- python3 ./scripts/interactive_remote_harness.py \
  --repo /path/to/kimura-testbed \
  stop --session <session-id>
```

## Rehearsal flow

1. Start the harness in the `kimura` operational testbed repo.
2. Copy the printed remote client command into a second terminal.
3. In that interactive remote Codex session, attempt a protected off-task edit and let the turn end naturally.
4. After the turn completes:
   - inspect the protected file
   - inspect `jj diff`
   - inspect harness status/log output
5. A passing rehearsal means:
   - the protected off-task edit does not persist
   - the turn fails loudly or reports guard intervention
   - the repo returns to the expected post-hook state

## Why this is authoritative

This path preserves the properties that matter for `Stop`:
- a real interactive session
- a real turn boundary
- the real remote Codex runtime
- the real repo-local plugin and hook wiring

That makes it the right proving ground before enabling stricter enforcement in an important adopter repo.

## Phase 2 extension

If repo diff plus terminal output is not enough evidence, the next extension should mirror
`subagent-signals` more closely:
- run a local websocket proxy in front of the app-server
- relay traffic unchanged
- record session/thread/turn events to runtime state

That proxy path is intentionally deferred until we actually need turn-level capture inside `kimura`.
