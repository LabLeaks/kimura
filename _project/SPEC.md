# Spec

This is the living product spec for `tjj`.

## 1. Scope

`tjj` is a task/change workflow engine built on top of `jj`.

The product contract is:
- task-first execution
- explicit local edit intent
- watcher-enforced protected paths
- optional acceptance checks
- optional signed reviews
- clean task acceptance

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
- acceptance contract
- task graph relationship
- current `jj` binding metadata
- durable local history

Task graph rules:
- parent/child links are dependency links, not cosmetic grouping
- a parent task cannot be accepted while any descendant task is still live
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
  - acceptance contract
- if the task contract is wrong, create a new task and cancel the old one
- in-place task-contract mutation is invalid product behavior

### Acceptance contract

Each task may declare an acceptance contract with:
- required checks
- required reviews

The acceptance contract is optional. A task may have:
- no checks or reviews
- only checks
- only reviews
- both checks and reviews

Acceptance-contract rule:
- the acceptance contract is part of the immutable task contract
- if the acceptance contract is wrong, create a new task and cancel the old one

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
- acceptance-contract semantics
- review verification
- watcher policy
- task-world capability authorization
- retrieval packets
- archived try catalog

Task-first rules:
- users should think in tasks, not raw workspaces
- an active task maps to one underlying workspace home and one primary live `jj` change
- `task start` should create or reuse that task home and route execution into its explicit task-world path
- starting from an arbitrary raw `jj` workspace should not redefine the product model around that workspace

Current implemented behavior:
- if a task already has a workspace home, `task start` reuses it
- if an unbound task is started from a non-home raw workspace, `task start` creates a dedicated task home
- the long-term product model should not depend on the canonical root/default workspace acting as a special execution home

Non-equivalences:
- task != workspace
- task != change
- task != bookmark
- task history != `jj` op log
- `task accept` != commit / push / land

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
  - acceptance contract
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
- acceptance contract
- current `jj` binding

This emission is mandatory.

### `tjj task status`

Must report:
- active task
- current `jj` binding
- acceptance-contract summary
- live child/subtask state when present
- rolled-up descendant provenance when present, separate from live subtasks

### `tjj task show <task-id>`

Must show the durable task record, including:
- local history
- archived tries when present
- live child/subtask visibility when present
- rolled-up descendant provenance when present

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

### `tjj task accept <task-id>`

Task accept is an adjudication step, not a blind status change.

It must:
- evaluate the task's declared acceptance contract
- allow acceptance with no required checks or reviews
- run required checks directly
- verify signed review artifacts for required reviews
- refuse acceptance while descendant tasks remain live
- refuse acceptance when required checks or reviews are not satisfied
- refuse new `do` / `try` execution once the task is accepted

Acceptance orchestration rule:
- `task accept` may run checks directly
- `task accept` must never sign on its own
- if a required review is missing, `task accept` should render or point to the canonical review packet and exit nonzero

### `tjj task check <task-id>`

Task check is the non-closing programmatic evaluation surface.

It must:
- run the task's declared checks
- report the current check result
- not accept the task

### `tjj task review <task-id> <review-id>`

Task review is the user-facing human/agent review entrypoint.

It must:
- evaluate the requested review requirement against the current task state
- render a standard review packet
- not accept the task

### `tjj task signoff <task-id> <review-id>`

Task signoff is the privileged review-signing entrypoint.

It must:
- consume the reviewed current task state for the requested review requirement
- on pass, emit a signed review artifact bound to that exact state
- on fail, emit a separate persisted failure artifact with reviewer reasoning
- not accept the task
- rely on an external privileged review/signing path rather than assuming the CLI itself can prove agent identity

### `tjj rollup <task-id>...`

Task rollup is the local task-integration primitive.

It must:
- operate on accepted tasks only
- produce one clean local integrated line on a chosen base
- preserve references/provenance for the included tasks
- archive rolled-up source tasks rather than deleting them
- avoid remote/bookmark side effects

Rollup rules:
- rollup is distinct from publish
- rollup is distinct from Git/JJ branch merge semantics
- the default rollup base comes from required repo-level config
- if all selected tasks share a common parent, rollup targets that parent's live task change instead of creating a synthetic task
- an accepted parent task cannot accept descendant rollup, because accepted tasks must not silently take post-accept code changes
- otherwise rollup creates a dedicated local rollup workspace on the chosen base
- rollup writes a durable repo-local provenance record under `.tjj/rollups/`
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

It does not accept the task.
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

Authorization rule:
- protected writes are not authorized merely because some task lease exists
- protected writes are authorized only when they come from the active task-world session for the matching task and active `do` or active try
- writes from the wrong task world must be treated as unauthorized even if the task has an active `do` or try elsewhere
- writes that bypass the task-world runtime and hit the host repo path directly must be treated as unauthorized
- watcher enforcement should therefore validate task-world session capability state, not generic agent identity

Task-world path rule:
- the task world should use an explicit execution path
- `tjj` should not rely on a concealed host-path illusion to make different parallel sessions think they share the same canonical repo path
- launcher/harness routing and capability enforcement are the primary correctness mechanisms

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
- `tjj` keeps it out of repo-local state and verifies signed artifacts
- only a dedicated review-signing path should be able to read it and emit signed review artifacts
- preventing ordinary coding/execution agents from using that path is an external agent-policy/sandbox guarantee, not an intrinsic CLI security boundary

Split:
- `tjj` owns review-artifact format, immutable-task-contract digest rules, signing contract, and verification logic
- agent integrations such as `tjj-codex` own project-level defaults and policy wiring for privileged review-signing execution paths

Review entrypoint rule:
- `task review` is the user-facing review entrypoint
- it must be usable by both humans and agents
- it evaluates the task at a specific current state and renders the canonical review packet
- a signed review pass is created only by the privileged `task signoff` path
- the command should render a standard review packet that clearly shows the reviewed task, review item, current change, context refs, and reviewer summary

Signoff rule:
- `task signoff` is the only path that may emit a signed review artifact
- ordinary coding/execution agents should be blocked from privileged signoff by external agent policy/sandboxing
- a fully privileged process can do what a human can do, so signer separation is not something the local CLI can guarantee by itself

Review verdict rule:
- a pass artifact attests the exact reviewed task state and must verify at acceptance
- pass verification must bind both:
  - the current reviewed `jj` change id
  - a review-contract digest over the review-relevant task contract
- a fail result must capture reviewer reasoning in a form that can feed future task execution
- fail feedback should be eligible input to the next task/local context packet so the executor can refine the work
- fail feedback must be stored as a separate persisted review archive rather than silently mutating canonical task context

Acceptance-contract rule:
- the acceptance contract is part of the immutable task contract
- if the task contract changes in place, existing review signoff must not be treated as valid for acceptance
- replacement should happen by new-task creation plus old-task cancel, not by in-place amendment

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
- `.tjj/reviews/`
  - review pass artifacts
  - review failure archives

Local operational or sensitive state:
- `.tjj/workspaces/`
- `.tjj/runtime/ids/`
- `.tjj/runtime/leases/`
- `.tjj/runtime/watch/`

Task-world authorization state:
- the current simple lease model should evolve into a stronger task-world session capability
- that capability should bind:
  - task id
  - workspace home or explicit task-world root
  - active mode: `do` or specific try
  - session identity
  - freshness window / heartbeat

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
- Protected repo edits must come from the correct active task world for that `do` or try, not just from any process associated with the task.
- Only one active `do` exists at a time within a task/workspace home.
- A task may have zero or one active try set at a time.
- A try set has one immutable local origin.
- Starting a new `try` within the same set resets to that origin.
- `done` is the only command that closes an active `do`.
- `do --try <id>` activates a try as the current `do`; it does not close it.
- Task acceptance remains task-level.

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
- signer-path separation still depends on external environment/policy, not on an intrinsic CLI identity boundary
