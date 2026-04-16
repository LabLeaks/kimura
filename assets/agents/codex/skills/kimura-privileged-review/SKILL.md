---
name: kimura-privileged-review
description: Use only in the privileged review session for kimura task review attestation and final acceptance.
---

# kimura Privileged Review

This skill is for the privileged review path only.

It supplements the embedded privileged review session template. The review
session should still remain narrow even if this skill is absent.

## Rules

1. Do not use this session for general coding changes.
2. Start from the prepared review packet, current diff, and any provided work wire audit instead of guessing from the final workspace alone.
3. Use it to run the narrow approval and closure surface:

```sh
kimura task check <task-id>
kimura task accept <task-id>
```

4. Treat approval authority as separate from ordinary task execution authority.
5. If the code is incomplete, the process evidence is missing, or the task is not ready, stop without accepting and report the blocker.
6. If `kimura task accept` is blocked by workflow or state issues rather than by missing code, report that as an explicit review blocker instead of continuing as a general coding session.
7. If review findings require new code, return the task to the ordinary coding session instead of continuing to edit here.
