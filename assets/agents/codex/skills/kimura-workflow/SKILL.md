---
name: kimura-workflow
description: Use in kimura-managed repos to keep ordinary coding work inside kimura task workspaces instead of ad hoc jj workspaces or direct task closure paths.
---

# kimura Workflow

Use this skill when working in a repo that is managed by `kimura`.

This skill supplements the embedded `kimura` session rules. The ordinary
session template still provides the baseline lifecycle contract even if this
skill is missing.

## Rules

1. Start by checking the current task surface:

```sh
kimura task status
```

2. Prefer the `kimura` task lifecycle over direct `jj workspace` mutation.
3. Ordinary coding work should flow through:
   - `kimura do ...`
   - `kimura try ...`
   - `kimura done`
4. Open `kimura do` or `kimura try` before making repo-visible file edits.
5. Close any opened `kimura do` or `kimura try` before stopping.
6. You may create child tasks with plain `kimura task create ...` when decomposition helps, but do not use `kimura task create --root` or `kimura task create --parent ...` from the ordinary session.
7. Do not close tasks from the ordinary coding path and do not run `kimura task accept` from the ordinary session.
8. Treat repo-installed hooks, Codex rules, and local watcher behavior as guardrails, not as the primary workflow contract.

## When to escalate

- If a task needs review attestation or final acceptance, stop ordinary coding work and hand off to the privileged review session instead of improvising around the separation.
- If a task is blocked by workflow state instead of by code changes, stop and report the blocker rather than silently leaving a stranded open `do` or `try`.
- The baseline split is: ordinary work owns local task execution; privileged review owns `kimura task check` and `kimura task accept`.
