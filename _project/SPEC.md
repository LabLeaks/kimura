# Spec

This is the living product spec for `tjj`.

## 1. Scope

`tjj` is a task/change workflow engine built on top of `jj`.

The product contract is:
- task-first execution
- explicit local edit intent
- watcher-enforced protected paths
- optional close checks
- optional signed reviews
- clean task closure

## 2. Product Objects

### Repo config

Repo-local config lives in `.tjj.toml`.

It defines repo workflow policy such as:
- verification commands
- canonical refs/defaults
- required rollup base
- protected-path configuration
- review defaults

### Task

The task is the primary execution object.

A task owns:
- identity
- immutable contract
- planned work
- context refs/guidance
- close contract
- task graph relationship
- current `jj` binding metadata
- durable local history

Task graph rules:
- parent/child links are dependency links, not cosmetic grouping
- a parent task cannot close while any descendant task is still open
- child tasks inherit parent context recursively by default
- descendant work must roll up into the parent before the parent participates in higher-level rollup
- adding child tasks is allowed even though the parent task contract is immutable

Task identity rules:
- task ids are plain monotonic integers
- titles are part of the immutable task contract, not identity
- canonical task paths use task ids only

Task contract rule:
- a task contract is immutable after creation
- immutable task contract means:
  - title
  - description
  - planned work
  - context refs/guidance
  - close contract
- if the task contract is wrong, create a new task and cancel the old one
- in-place task-contract mutation is invalid product behavior

### Close contract

Each task may declare a close contract with:
- required checks
- required reviews

The close contract is optional. A task may have:
- no checks or reviews
- only checks
- only reviews
- both checks and reviews

Close-contract rule:
- the close contract is part of the immutable task contract
- if the close contract is wrong, create a new task and cancel the old one

### Review artifact

Required review completion must be represented by a signed artifact, not by raw secret input or chat output.

### Local change layer

Inside a task, local execution is governed by:
- `do`
- `try`
- `done`

This is not a second task system. It is the bounded local execution layer inside a task.

## 3. `jj` / `tjj` Boundary

`jj` owns substrate:
- repo/workspace/change mechanics
- bookmarks and all Git/remote interop
- operation-log-based recovery
- restore/status/diff primitives

`tjj` owns workflow semantics:
- tasks
- close-contract semantics
- review verification
- watcher policy
- lease authorization
- retrieval packets
- archived try catalog

Task-first rules:
- users should think in tasks, not raw workspaces
- an active task maps to one underlying workspace home and one primary live `jj` change
- `task start` should create or reuse that task home
- starting from an arbitrary raw `jj` workspace should not redefine the product model around that workspace

Current implemented behavior:
- if a task already has a workspace home, `task start` reuses it
- if an unbound task is started from a non-home raw workspace, `task start` creates a dedicated task home
- if an unbound task is started from the canonical root/default workspace, that workspace becomes the initial task home

Non-equivalences:
- task != workspace
- task != change
- task != bookmark
- task history != `jj` op log
- `task close` != commit / push / land

Bookmark/remote rule:
- bookmarks remain native `jj` substrate
- `tjj` does not own push, fetch, remotes, publication, or landing
- `tjj` should not wrap bookmark/remote workflows as first-class product commands

## 4. Lifecycle

### `tjj init`

Must:
- bootstrap `tjj` inside the current repo
- work with an existing `jj` repo
- work with an existing plain Git repo by adopting colocated `jj`
- work in an empty directory when an explicit `--vcs` mode is requested
- keep Git compatibility first-class

Fresh repos start with:
- no protected paths

### `tjj task create`

Must:
- create the task envelope
- write the immutable task contract:
  - title
  - description
  - planned work
  - context
  - close contract
- return the new task id

Default parenting rule:
- if the current active task exists, infer it as `parent_task`
- `--parent` overrides
- `--no-parent` forces a root task

Default child-context rule:
- child tasks inherit parent context recursively by default
- this context inheritance is part of the task-first execution model
- an `--isolated` escape hatch is deferred and must not ship yet

Template rule:
- a default task template is inherited automatically when present
- an explicit template overlays on top of the default template

### `tjj task start <task-id>`

Must:
- activate an existing task's execution home
- emit the execution brief immediately

The execution brief must include:
- task identity
- description
- planned work
- context pack
- close contract
- current `jj` binding

This emission is mandatory.

### `tjj task status`

Must report:
- active task
- current `jj` binding
- close-contract summary
- visible child/subtask state when present

### `tjj task show <task-id>`

Must show the durable task record, including:
- local history
- archived tries when present
- child/subtask visibility when present

### `tjj task cancel <task-id>`

Universal abandon/remove verb.

Behavior:
- draft or no-history tasks are hard deleted by default
- started/history-bearing tasks are archived by default
- `--no-archive` is the explicit destructive override
- cancel cascades through descendants recursively
- descendants with no execution history may be deleted
- descendants with execution history must be archived
- if any descendant has execution history, the canceled parent must also be archived even if the parent itself has no local history
- active workspace/runtime bindings for the task are cleared
- task ids are never reused

### `tjj task close <task-id>`

Task close is an adjudication step, not a blind status change.

It must:
- evaluate the task's declared close contract
- allow closure with no required checks or reviews
- run required checks directly
- verify signed review artifacts for required reviews
- refuse closure while descendant tasks remain open
- refuse closure when required checks or reviews are not satisfied
- refuse new `do` / `try` execution once the task is closed

Close orchestration rule:
- if a required review is configured as noninteractive, `task close` may invoke that review path directly
- if a required review is human, `task close` must stop and render the review packet for the human reviewer rather than silently bypassing the review gate

### `tjj task check <task-id>`

Task check is the non-closing programmatic evaluation surface.

It must:
- run the task's declared checks
- report the current check result
- not close the task

### `tjj task review <task-id> <review-id>`

Task review is the user-facing human/agent review entrypoint.

It must:
- evaluate the requested review requirement against the current task state
- render a standard review packet
- on pass, emit a signed review artifact bound to that exact state
- on fail, emit a separate persisted failure artifact with reviewer reasoning
- not close the task

Review-mode rule:
- reviews may be human or noninteractive
- noninteractive reviews may be run by an authorized agent path
- human reviews require an actual human decision, even if `task close` prepares the packet

### `tjj rollup <task-id>...`

Task rollup is the local task-integration primitive.

It must:
- operate on closed tasks only
- produce one clean local integrated line on a chosen base
- preserve references/provenance for the included tasks
- archive rolled-up source tasks rather than deleting them
- avoid remote/bookmark side effects

Rollup rules:
- rollup is distinct from publish
- rollup is distinct from Git/JJ branch merge semantics
- the default rollup base comes from required repo-level config
- subtask rollup is fractal: descendants roll up into their parent before the parent rolls up further
- rollup does not collapse multiple tasks into one new task identity
- rollup should map onto native `jj` graph operations rather than inventing a parallel VCS layer

## 5. Local Change Model

### `tjj do "description"`

Starts a fresh active linear local change boundary from the current live task state.

Must:
- declare local intent
- build and emit the local retrieval packet
- open the active linear change scope

If a try set is active:
- archive the active try
- return to linear mode
- start a fresh `do`

### `tjj try "description"`

Starts or continues a speculative try set.

First try in a set:
- records the shared try origin
- opens a speculative branch from that origin

Later try in the same set:
- archives the current speculative branch
- resets to the try-set origin
- opens a new speculative branch from that same origin

### `tjj do --this`

Promotes the current active try into the active linear `do`.

### `tjj do --try <id>`

Promotes an archived try into the active linear `do`.

Rules:
- archived try ids are plain auto-increment integers scoped to the task
- archived tries are durable task-local history
- archived tries may point at native `jj` changes
- archived tries are not guaranteed to reapply cleanly against later task state

### `tjj done`

Closes the active `do` and records its resulting checkpoint/state.

It does not close the task.

At minimum the checkpoint record must capture:
- local intent/description
- workspace home
- resulting `jj` change id
- recorded time

## 6. Retrieval Model

The task context is broad. `do` context is local.

Inputs to retrieval packet construction may include:
- local intent
- optional seed files
- optional seed symbols
- nearby definitions/references
- nearby tests
- recent nearby diffs
- nearby docs/patterns/standards

Rule:
- seed files/symbols are retrieval anchors, not write allowlists

## 7. Watcher and Protected Paths

Primary enforcement model:
- `tjj watch` is the authoritative enforcement path
- enforcement is restore-after-write, not syscall-level denial

Watcher contract:
- if protected repo files change without an active task-scoped authorized local execution path
- `tjj` restores the protected paths immediately
- unauthorized persistent repo state must not remain
- watcher failure/tamper paths must fail closed rather than disabling enforcement
- deleting or damaging `.tjj` state must not become an escape hatch

Commands:
- `watch start`
- `watch status`
- `watch stop`
- `watch add`
- `watch remove`
- `watch list`

Session-local overlays:
- `--add <scope>`
- `--ignore <scope>`

Escape hatch:
- there is no separate bypass feature
- the explicit off-road path is turning the watcher off

## 8. Review Model

Required review is meaningful only if normal execution agents cannot self-approve it.

Intended trust model:
- the signing secret lives in the per-user XDG `tjj` state root, not in repo-local state
- normal execution agents cannot read it
- only a dedicated review-signing path can read it
- only that path emits signed audit artifacts

Split:
- `tjj` owns review-artifact format, immutable-task-contract digest rules, signing contract, and verification logic
- `tjj-codex` owns the privileged review-signing execution path

Review entrypoint rule:
- `task review` is the user-facing review entrypoint
- it must be usable by both humans and agents
- it evaluates the task at a specific current state and, on pass, signs that exact state
- a signed review pass is not a bit flip; it is attestation over concrete task state
- if the reviewed task state changes afterward, the pass artifact must no longer validate for close
- the command should render a standard review packet that clearly shows the reviewed task, review item, current change, context refs, and reviewer summary

Review verdict rule:
- a pass artifact attests the exact reviewed task state and must verify at close
- pass verification must bind both:
  - the current reviewed `jj` change id
  - a review-contract digest over the review-relevant task contract
- a fail result must capture reviewer reasoning in a form that can feed future task execution
- fail feedback should be eligible input to the next task/local context packet so the executor can refine the work
- fail feedback must be stored as a separate persisted audit archive rather than silently mutating canonical task context

Close-contract rule:
- the close contract is part of the immutable task contract
- if the task contract changes in place, existing review signoff must not be treated as valid for close
- replacement should happen by new-task creation plus old-task cancel, not by in-place amendment
- required review entries must declare whether they are human or noninteractive so `task close` knows whether it may invoke them directly

`tjj` must trust:
- valid signed review pass artifacts

`tjj` must not trust:
- raw secret input
- chat output
- memory of a prior review

## 9. Storage Model

Versioned durable artifacts:
- `.tjj/tasks/`
- `.tjj/tasks/archive/`
- `.tjj/audits/`
  - review pass artifacts
  - review failure archives

Local operational or sensitive state:
- `.tjj/workspaces/`
- `.tjj/runtime/ids/`
- `.tjj/runtime/leases/`
- `.tjj/runtime/watch/`

User-local sensitive state outside the repo:
- XDG `tjj` state root
  - signing secret

Rules:
- task files are canonical task metadata
- review artifacts are durable adjudication records
- failed-review artifacts are durable archived reviewer feedback records
- runtime state is operational, not canonical product history

## 10. Invariants

- Every edit in protected repo space must happen inside an active task.
- Protected repo edits should be attributable to an active `do` or active try.
- Only one active `do` exists at a time within a task/workspace home.
- A task may have zero or one active try set at a time.
- A try set has one immutable local origin.
- Starting a new `try` within the same set resets to that origin.
- `done` is the only command that closes an active `do`.
- `do --try <id>` activates a try as the current `do`; it does not close it.
- Task closure remains task-level.

## 11. Non-goals

`tjj` should not become:
- a generic issue tracker
- a second planning system beside the repo
- a second recovery system beside `jj`
- a file-allowlist-based local execution model
- a magical stale-diff replay engine

## 12. Current Implementation Gaps

Known gaps relative to target spec:
- retrieval packet inputs are not yet fully populated beyond the currently implemented anchors
- `task close` verifies signed review artifacts but does not yet invoke the privileged review flow itself
- `task check` / `task review` are not yet the implemented CLI surface names
- immutable task-contract enforcement is not yet implemented
- human-vs-noninteractive review mode is not yet modeled in task data or CLI behavior
