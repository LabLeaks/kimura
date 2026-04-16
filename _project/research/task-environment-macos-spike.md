# Task Environment macOS Spike

This note spikes the macOS-specific path for the required `kimura` task UX:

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
- humans and agents both get the same transformed project environment
- this must work on macOS, so Linux-only namespace tricks are insufficient

One additional requirement is now explicit:
- multiple parallel sessions must each see their own task environment as canonical at the same time

So the real requirement is not a single global project remap.
It is session-scoped project-root substitution.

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

- keep `kimura` as the authority for task/workspace state
- treat explicit task-environment paths plus capability enforcement as the mainline model
- keep macOS mounted-path research as optional supporting work
- use Fuse-T only as an exploratory substrate candidate, not as the current core plan

One framing correction is now explicit:

- the task-environment goal is not full machine isolation
- if the product wanted a truly different computer with a fully separate
  toolchain, containers would already be the more direct answer
- task environments are instead about same-machine project-scope isolation,
  task-scoped scratch, and workflow-authority separation while preserving normal
  host tooling when policy allows it

This should be treated as supporting research, not as the whole task-environment plan.

## Suggested Prototype Shape

Prototype target:

- optional mounted task-environment paths, not hidden canonical-path illusion
- explicit per-session paths
- everything outside the project root remains the host view
- humans and agents both run inside a session-routed task environment when the launcher chooses that path

Likely prototype questions:

1. Can a Fuse-T-backed passthrough/mirror filesystem mount at the project path cleanly enough for editor/CLI/agent use?
2. Does the mounted world preserve enough file behavior for `jj`, editors, watchers, and build tools?
3. What is the performance penalty for normal coding workflows?
4. How do multiple parallel sessions each get their own canonical task environment at once?
5. What mount/unmount/session orchestration is required for humans and agents?
6. What fallback is needed when the task-environment runtime is unavailable?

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
- `spikes/task_environment_macos/ro_mirror_fs.c`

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
- a macOS userspace filesystem can project one tree at another path with behavior good enough for the first task-environment embodiment spike

### What this proves

The spike proves:
- the macOS userspace filesystem path is real, not hypothetical
- the project-root substitution idea is technically plausible on this machine
- the next problem is no longer "can we mount anything at all"

The spike does not yet prove:
- writable project-root substitution
- editor compatibility
- `jj` correctness inside the mounted task environment
- watcher correctness inside the mounted task environment
- same-canonical-path session embodiment
- parallel session embodiment where multiple task environments coexist cleanly

### Immediate next spike boundary

The next spike should stay narrow:

1. add writable passthrough behavior
2. mount a task-style tree that looks more like a real project root
3. run basic repo tooling against that mounted view
4. measure whether path, metadata, and performance behavior are acceptable for normal task work
5. determine what parallel session model is actually possible on macOS:
   - distinct mounted sibling paths per session
   - true same-path canonical embodiment via a launcher/runtime trick
   - or some hybrid

## Writable Passthrough Follow-On

The next spike has now partially been executed too.

### What was added

The minimal mirror filesystem was extended into a writable passthrough spike with support for:
- create
- open/read/write
- truncate
- flush/release
- mkdir/rmdir
- unlink
- rename
- utimens

This is still a spike, not a production filesystem.

### What worked

On a disposable backing directory:
- creating files through the mounted view worked
- rewriting existing files through the mounted view worked
- the backing directory reflected those changes

On a real `jj` workspace mounted at a sibling path:
- `jj root` succeeded inside the mounted view
- `jj status` succeeded inside the mounted view
- creating a file through the mounted view was visible to `jj`

So the current conclusion is stronger than after the first spike:
- writable task-environment embodiment is plausible
- `jj` can operate inside the mounted path at least for basic status/root flows

### Main blocker found

The mounted repo path also produced macOS AppleDouble sidecar files like:
- `._mounted_probe_2.txt`

`jj status` then surfaced those sidecars as real added files.

That is a serious product blocker.
Even if the mounted world "works", it is not acceptable if normal macOS behavior pollutes repo state with synthetic sidecar files.

The deeper issue is not limited to repo-root content files.
The live FUSE trace also showed churn inside `.jj/working_copy`, including patterns like:
- `._working_copy.lock`
- `.fuse_hidden...`
- temporary-file rename/unlink churn around `checkout` and lock handling

So the next spike must treat this as a real metadata/locking compatibility problem, not just a cosmetic Finder sidecar issue.

### Likely interpretation

The current spike does not implement richer macOS metadata behavior such as:
- xattrs
- resource-fork-related expectations
- other metadata handling that may cause Finder or system libraries to emit AppleDouble sidecars

So the likely next technical question is:
- can the task-environment runtime suppress `._*` sidecar creation by handling the relevant metadata paths correctly

### Updated conclusion

The writable spike is promising but not yet good enough.

What is now proven:
- Fuse-T-backed project-root substitution is viable
- writable passthrough is viable
- basic `jj` repo operations are viable inside the mounted view

What is still unresolved:
- eliminating `._*` sidecar pollution
- handling `.jj` lock/temp-file behavior without synthetic filesystem debris
- determining whether editors and other tools trigger similar metadata artifacts
- defining a viable parallel-session embodiment model

## Product Implication

The spike still matters, but it is no longer the entire answer.

The core product direction is now:
- explicit task-environment paths
- harness routing
- capability-based watcher authorization

Mounted macOS task environments are only valuable if they clearly improve that model without creating path confusion or metadata churn.
