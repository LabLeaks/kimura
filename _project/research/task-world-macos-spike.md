# Task World macOS Spike

This note spikes the macOS-specific path for the required `tjj` task UX:

- the user or agent should be "in the task"
- the project root should present the task's isolated working tree
- the rest of the filesystem should behave normally
- side effects outside the project are allowed when desired
- project-local parallelism and isolation are the actual goal

This is not a normal container requirement.
It is closer to a project-root filesystem substitution or overlay.

## Requirement

The desired model is an "inside-out container":

- outside the project root, the host filesystem is unchanged
- at the project root, the session sees the task-specific workspace view
- humans and agents both get the same transformed project world
- this must work on macOS, so Linux-only namespace tricks are insufficient

## Research Summary

### 1. Raw `jj workspace` is not enough

Native `jj` workspaces are directory-based.
They do not provide a same-path virtual project world.

That means plain `jj workspace add` plus `cd` is insufficient for the desired task UX.

Sources:
- `jj` working-copy docs: https://docs.jj-vcs.dev/latest/working-copy/
- `jj` CLI reference: https://docs.jj-vcs.dev/latest/cli-reference/

### 2. Fuse-T is the strongest current macOS candidate

Fuse-T is a kext-less macOS FUSE runtime.
It explicitly targets modern macOS userspace filesystems without a kernel extension.

Important properties:
- userspace filesystem runtime
- practical install/distribution story
- existing FUSE filesystems can be ported with relatively low API churn
- the wiki explicitly points developers at mirror-filesystem examples such as `fusexmp_fh`

That makes it the strongest current candidate for a custom project-root mirror/overlay-style filesystem on macOS.

Sources:
- Fuse-T site: https://www.fuse-t.org/
- Fuse-T repository/README: https://github.com/macos-fuse-t/fuse-t
- Fuse-T wiki: https://github.com/macos-fuse-t/fuse-t/wiki

### 3. Fuse-T does not make project-root overlay turnkey

Fuse-T is promising substrate, not an off-the-shelf answer.

Important warning sign:
- Fuse-T has an open issue for overlay filesystem support

That means the desired project-root substitution likely requires custom filesystem work rather than a ready-made toggle.

Source:
- Fuse-T issues: https://github.com/macos-fuse-t/fuse-t/issues

### 4. FSKit is interesting but currently looks less directly aligned

FSKit is Apple's userspace filesystem framework.
It is real and current, but the public signs suggest caution for this specific use case:

- FSKit is still relatively young
- public forum guidance still points people to `mount`
- visible limitations remain around mount behavior and tooling expectations
- third-party docs indicate FSKit-backed mounts may be constrained around mount locations and parity with older backends

So FSKit is worth tracking, but today it does not look like the shortest path to the desired project-root substitution UX.

Sources:
- Apple FSKit docs: https://developer.apple.com/documentation/fskit/fsunaryfilesystem
- Apple forums on mounting FSKit volumes: https://developer.apple.com/forums/thread/797485
- Apple forums on FSPathURLResource mounting: https://developer.apple.com/forums/thread/799283
- macFUSE wiki FSKit backend limitations: https://github.com/macfuse/macfuse/wiki/FUSE-Backends

## Current Conclusion

For macOS, the most promising path is:

- keep `tjj` as the authority for task/workspace state
- research a task-world runtime that mounts a task-specific project-root view
- use Fuse-T as the leading substrate candidate for that runtime

This should be treated as first-class product research, not a deferred nice-to-have.

## Suggested Prototype Shape

Prototype target:

- a task-world launcher/runtime, not a full container
- only the project root is replaced by the task-specific view
- everything outside the project root remains the host view
- humans and agents both run inside that same mounted task world

Likely prototype questions:

1. Can a Fuse-T-backed passthrough/mirror filesystem mount at the project path cleanly enough for editor/CLI/agent use?
2. Does the mounted world preserve enough file behavior for `jj`, editors, watchers, and build tools?
3. What is the performance penalty for normal coding workflows?
4. What mount/unmount/session orchestration is required for humans and agents?
5. What fallback is needed when the task-world runtime is unavailable?

## Minimal Spike Execution

The first real spike has now been executed locally on this machine.

### Local substrate findings

The machine already has a usable macOS userspace filesystem toolchain present:
- FUSE-compatible headers under `/usr/local/include/fuse`
- Fuse-T-compatible libraries under `/usr/local/lib`
- `pkg-config --cflags --libs fuse-t` resolves successfully

That was enough to compile a minimal read-only mirror filesystem without installing new dependencies.

### Minimal filesystem spike

Spike artifact:
- `spikes/task_world_macos/ro_mirror_fs.c`

What it does:
- mounts one backing directory at another path
- serves directory listing and file reads
- rejects writes

Minimal outcome:
- compile succeeded
- mount succeeded outside the sandbox
- mounted directory listing worked
- mounted file reads worked
- writes were rejected as expected by the read-only spike

Observed mount behavior:
- the first in-sandbox attempt failed with `short read on fuse device`
- rerunning the exact same mount outside the sandbox succeeded

That strongly suggests the viability question is now answered:
- a macOS userspace filesystem can project one tree at another path with behavior good enough for the first task-world embodiment spike

### What this proves

The spike proves:
- the macOS userspace filesystem path is real, not hypothetical
- the project-root substitution idea is technically plausible on this machine
- the next problem is no longer "can we mount anything at all"

The spike does not yet prove:
- writable project-root substitution
- editor compatibility
- `jj` correctness inside the mounted task world
- watcher correctness inside the mounted task world
- same-canonical-path session embodiment

### Immediate next spike boundary

The next spike should stay narrow:

1. add writable passthrough behavior
2. mount a task-style tree that looks more like a real project root
3. run basic repo tooling against that mounted view
4. measure whether path, metadata, and performance behavior are acceptable for normal task work

## Product Implication

This is not optional UX polish.

If task isolation is core to `tjj`, then macOS task-world embodiment is part of the product, not just shell ergonomics.
