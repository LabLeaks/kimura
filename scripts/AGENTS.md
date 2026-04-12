# kimura Scripts

This folder will hold the first `kimura` command implementations:
- `task create`
- `task start`
- `task status`
- `task check`
- `task review`
- `task signoff`
- `task accept`
- `rollup`

Current real files:
- `stop_guard.py`
- `interactive_remote_harness.py`
- `smoke_cli.sh`

The implementation target is the Rust CLI under `../src/cli/`.

## Current smoke coverage

Run:

```bash
./scripts/smoke_cli.sh
```

This builds the Rust CLI through `mise`, creates a fresh temp repo, and smokes:
- `init --vcs jj`
- `template list|create|show`
- `task create|start|status|cancel|check|review|signoff|accept`
- `try`
- `do --this`
- `done`
- `rollup`
- `watch add|remove|start|status|stop`
