/**
@group TASK_LAUNCH.CONFIG
Task-owned work and review launch configuration.

@spec TASK_LAUNCH.CONFIG.MISSING_WORK_CONFIG_IMPLIES_HUMAN_ONLY_WORK
@planned
Tasks without `work` configuration are implicitly human-only for ordinary work and are not eligible for `kimura task work`.

@spec TASK_LAUNCH.CONFIG.MISSING_REVIEW_CONFIG_IMPLIES_HUMAN_ONLY_REVIEW
@planned
Tasks without `review` configuration are implicitly human-only for privileged review work and are not eligible for `kimura task review`.

@spec TASK_LAUNCH.CONFIG.TEMPLATES_CAN_SEED_WORK_AND_REVIEW_CONFIG
Task templates may seed task `work` and `review` configuration so new tasks inherit launch defaults from the selected template.

@spec TASK_LAUNCH.CONFIG.REPO_DEFAULTS_CAN_SEED_WORK_AND_REVIEW_PRESETS
Repo configuration may seed default task `work` and `review` presets so new tasks inherit launch defaults even before template overlays.

@spec TASK_LAUNCH.CONFIG.REPO_DEFAULTS_CAN_SEED_WORK_AND_REVIEW_TASK_ENVIRONMENT_POLICIES
Repo configuration may seed default task-environment policy references for task `work` and `review` so new tasks inherit authority-shaping defaults even before template overlays.

@spec TASK_LAUNCH.CONFIG.REPO_CONFIG_CAN_DEFINE_NAMED_TASK_ENVIRONMENT_POLICIES
Repo configuration may define named task-environment policies with explicit capability-class lists so task launch references resolve against a canonical repo-local policy registry.

@spec TASK_LAUNCH.CONFIG.WORK_SUPPORTS_PRESET_OR_COMMAND
Task `work` configuration supports either a named preset or an explicit custom command instead of a fixed adapter schema.

@spec TASK_LAUNCH.CONFIG.REVIEW_SUPPORTS_PRESET_OR_COMMAND
Task `review` configuration supports either a named preset or an explicit custom command instead of a fixed adapter schema.

@spec TASK_LAUNCH.CONFIG.PRE_START_TASK_EDITS_CAN_CHANGE_WORK_AND_REVIEW_CONFIG
@planned
Task `work` and `review` configuration may be edited while the task is still unstarted.

@spec TASK_LAUNCH.CONFIG.STARTED_TASKS_FREEZE_WORK_AND_REVIEW_CONFIG
@planned
Once a task has been started, its `work` and `review` configuration is frozen instead of changing underneath a live or resumable launch target.

@spec TASK_LAUNCH.CONFIG.WORK_AND_REVIEW_CAN_REFERENCE_TASK_ENVIRONMENT_POLICY
Task `work` and `review` configuration support a stored `task_environment_policy` reference so launch authority can be shaped by named capability classes instead of only by preset choice.

@spec TASK_LAUNCH.CONFIG.TEMPLATES_CAN_SEED_WORK_AND_REVIEW_TASK_ENVIRONMENT_POLICIES
Task templates may seed task-environment policy references for `work` and `review` so created tasks inherit those authority-shaping defaults from the selected template.

@spec TASK_LAUNCH.CONFIG.UNKNOWN_TASK_ENVIRONMENT_POLICY_REFERENCE_FAILS_WORK_LAUNCH
If `task work` references an undefined task-environment policy name, launch fails with guidance instead of silently ignoring the reference.
*/

/**
@group TASK_LAUNCH.WORK
Task work-launch behavior for ordinary task work.

@spec TASK_LAUNCH.WORK.USES_TASK_WORK_CONFIG
`kimura task work` chooses its launch behavior from the task's `work` configuration instead of from an ad hoc CLI policy flag.

@spec TASK_LAUNCH.WORK.REJECTS_MISSING_WORK_CONFIG
`kimura task work` fails with guidance when the target task has no configured `work` launcher.

@spec TASK_LAUNCH.WORK.STARTS_OR_RESUMES_TASK_BEFORE_LAUNCH
`kimura task work` establishes the target task workspace through the ordinary task start or resume path before launching the configured work surface.

@spec TASK_LAUNCH.WORK.RUNS_CONFIGURED_LAUNCHER_IN_TASK_CONTEXT
`kimura task work` launches the configured preset or custom command inside the target task workspace instead of relying on shell-rc mutation in the caller's existing shell process.

@spec TASK_LAUNCH.WORK.MATERIALIZES_EXECUTION_PACKET
`kimura task work` materializes an execution packet for the target task and exports its path into the launched work context.

@spec TASK_LAUNCH.WORK.EXPORTS_REVISION_PACKET_WHEN_PRESENT
`kimura task work` exports the latest revision packet path into the launched work context when a prior task check left the task not ready to accept.

@spec TASK_LAUNCH.WORK.EXPORTS_RESOLVED_TASK_ENVIRONMENT_POLICY_WHEN_PRESENT
When task `work` references a named task-environment policy defined in repo config, `kimura task work` exports the resolved policy name and capability classes into the launched work context.

@spec TASK_LAUNCH.WORK.ONE_SHOT_PRESET_OVERRIDE_DOES_NOT_MUTATE_TASK_CONFIG
@planned
`kimura task work --preset <name>` uses the named preset only for that invocation while leaving the task's stored `work` configuration unchanged.
*/

/**
@group TASK_LAUNCH.REVIEW
Task review-launch behavior for privileged review work.

@spec TASK_LAUNCH.REVIEW.USES_TASK_REVIEW_CONFIG
`kimura task review` chooses its launch behavior from the task's `review` configuration instead of from an ad hoc CLI policy flag.

@spec TASK_LAUNCH.REVIEW.REJECTS_MISSING_REVIEW_CONFIG
`kimura task review` fails with guidance when the target task has no configured `review` launcher.

@spec TASK_LAUNCH.REVIEW.STARTS_OR_RESUMES_TASK_BEFORE_LAUNCH
`kimura task review` establishes the target task workspace through the ordinary task start or resume path before launching the configured review surface.

@spec TASK_LAUNCH.REVIEW.RUNS_CONFIGURED_LAUNCHER_IN_TASK_CONTEXT
`kimura task review` launches the configured preset or custom command inside the target task workspace instead of relying on shell-rc mutation in the caller's existing shell process.

@spec TASK_LAUNCH.REVIEW.MATERIALIZES_REVIEW_PACKET_AND_DIFF
`kimura task review` materializes a review packet and current diff for the target task and exports their paths into the launched review context.

@spec TASK_LAUNCH.REVIEW.EXPORTS_RESOLVED_TASK_ENVIRONMENT_POLICY_WHEN_PRESENT
When task `review` references a named task-environment policy defined in repo config, `kimura task review` exports the resolved policy name and capability classes into the launched review context.

@spec TASK_LAUNCH.REVIEW.EXPORTS_WORK_WIRE_AUDIT_WHEN_PRESENT
`kimura task review` exports the latest Codex work wire-audit path into the launched review context when the task has process-evidence from a prior session-backed Codex work run.

@spec TASK_LAUNCH.REVIEW.REVIEW_PACKET_REFERENCES_WORK_WIRE_AUDIT_WHEN_PRESENT
When a Codex work wire audit exists for the task, the materialized review packet references that audit as process evidence for required tool use and research adherence.

@spec TASK_LAUNCH.REVIEW.ONE_SHOT_PRESET_OVERRIDE_DOES_NOT_MUTATE_TASK_CONFIG
@planned
`kimura task review --preset <name>` uses the named preset only for that invocation while leaving the task's stored `review` configuration unchanged.
*/

/**
@group TASK_LAUNCH.POLICY
Task-environment launch policy model.

@spec TASK_LAUNCH.POLICY.STARTS_FROM_CODE_AND_TASK_SCRATCH_ISOLATION
@planned
Task-environment policy starts by isolating the repo code view and task-scoped scratch or runtime state rather than by trying to emulate a wholly separate machine.

@spec TASK_LAUNCH.POLICY.OMITS_SECRET_AND_CONTROL_SURFACES_BY_DEFAULT
@planned
Task-environment policy omits secret-bearing and control-bearing surfaces such as approval secrets, session auth material, and workflow authority state by default unless a narrower launch path explicitly injects them.

@spec TASK_LAUNCH.POLICY.PRESERVES_HOST_TOOLCHAIN_BY_DEFAULT
@planned
Task-environment policy preserves ordinary same-machine developer tooling by default instead of making host toolchains unavailable unless the launch path explicitly narrows them.

@spec TASK_LAUNCH.POLICY.SIDE_SURFACES_ARE_CAPABILITY_CLASSES
@planned
Named side surfaces such as build outputs, tool caches, simulator or device artifacts, scratch directories, and selected external folders are modeled as explicit capability classes in task-environment policy instead of as ad hoc preset-specific path exceptions.

@spec TASK_LAUNCH.POLICY.REVIEW_INJECTS_PRIVILEGED_SURFACES_EXPLICITLY
@planned
Privileged review launch paths inject their signing authority and other privileged review surfaces explicitly through task-environment policy instead of inheriting them from the ordinary work environment.
*/

/**
@group TASK_LAUNCH.RUNTIME
Central task-environment runtime manager behavior.

@spec TASK_LAUNCH.RUNTIME.REQUESTS_ARE_VERSIONED_AND_METADATA_BEARING
Task-environment runtime requests are versioned and carry explicit surface, preset, task-id, and workspace metadata instead of anonymous backend blobs.

@spec TASK_LAUNCH.RUNTIME.SELECTS_BACKEND_CENTRALLY
Task-environment runtime backend selection happens in one central Rust manager instead of being embedded separately in each launch preset.

@spec TASK_LAUNCH.RUNTIME.FAILS_CLOSED_WHEN_REQUIRED_BACKEND_UNAVAILABLE
When a task-environment launch requires hardened sandboxing and no supported backend is available, the central runtime manager fails closed with guidance instead of silently degrading into ambient execution.

@spec TASK_LAUNCH.RUNTIME.NONREQUIRED_BACKEND_CAN_FALL_BACK_TO_PASSTHROUGH
When a task-environment launch does not require hardened sandboxing and no native backend is available, the central runtime manager may fall back to explicit passthrough execution instead of failing closed.

@spec TASK_LAUNCH.RUNTIME.ENTRYPOINT_REQUIRES_CONFIG_FLAG
The task-environment runtime entrypoint requires `--config <path>` instead of inferring request files from ambient process state.

@spec TASK_LAUNCH.RUNTIME.RUNTIME_BIN_READS_REQUEST_AND_RUNS_SELECTED_BACKEND
The task-environment runtime binary reads a serialized runtime request from the configured path, validates it, selects one backend centrally, and returns the launched child exit status.

@spec TASK_LAUNCH.RUNTIME.PASSTHROUGH_BACKEND_RETURNS_CHILD_EXIT_AND_SANITIZES_PARENT_ENV
The passthrough backend returns the launched child exit code while starting from a clean child environment instead of inheriting arbitrary parent process variables.

@spec TASK_LAUNCH.RUNTIME.MACOS_BACKEND_COMPILES_SEATBELT_LAUNCH
On macOS, the central runtime manager compiles the sandbox request into a seatbelt launcher and profile instead of embedding seatbelt assembly in individual presets.

@spec TASK_LAUNCH.RUNTIME.LINUX_BACKEND_COMPILES_BUBBLEWRAP_LAUNCH
On Linux, the central runtime manager compiles the sandbox request into a bubblewrap launcher instead of embedding bubblewrap assembly in individual presets.

@spec TASK_LAUNCH.RUNTIME.LINUX_BACKEND_SUPPORTS_WEAKER_NESTED_CONTAINER_MODE
On Linux, the central runtime manager may compile a weaker nested-container bubblewrap launch that binds the host `/proc` tree instead of trying to create a fresh proc mount when the explicit weaker nested mode is enabled.

@spec TASK_LAUNCH.RUNTIME.LINUX_BACKEND_SUPPORTS_HELPER_CAPABLE_BUBBLEWRAP
On Linux, the central runtime manager may invoke a helper-capable bubblewrap binary directly so hardened task environments still work on hosts that block unprivileged user namespaces for ordinary users.

@spec TASK_LAUNCH.RUNTIME.LINUX_BACKEND_AUTODETECTS_CANONICAL_HELPER_PATH
On Linux, the central runtime manager auto-detects the canonical helper-capable bubblewrap path at `/usr/local/libexec/kimura/bwrap-helper` before falling back to ordinary system `bwrap` lookup.

@spec TASK_LAUNCH.RUNTIME.LINUX_BACKEND_FAILS_WITH_HELPER_GUIDANCE_WHEN_UNPRIVILEGED_USERNS_BLOCKED
When a Linux host blocks unprivileged user namespaces and no helper-capable bubblewrap binary is configured, the central runtime manager fails closed with guidance to run `kimura runtime install-linux-bwrap-helper` or configure `KIMURA_TASK_ENVIRONMENT_RUNTIME_LINUX_BWRAP_BIN` instead of surfacing a low-signal bubblewrap uid-map error.

@spec TASK_LAUNCH.RUNTIME.LINUX_HELPER_INSTALL_COMMAND_WRITES_CANONICAL_HELPER_COPY
On Linux, `kimura runtime install-linux-bwrap-helper` installs a canonical bubblewrap helper copy at `/usr/local/libexec/kimura/bwrap-helper` by default so hardened task environments can use a stable host setup path on systems that restrict unprivileged user namespaces.

@spec TASK_LAUNCH.RUNTIME.LINUX_HELPER_INSTALL_COMMAND_REQUIRES_ROOT
On Linux, `kimura runtime install-linux-bwrap-helper` refuses to install the helper copy without effective root privileges instead of writing a misleading nonfunctional helper binary.
*/

/**
@group TASK_LAUNCH.PRESETS
Named work and review launch presets.

@spec TASK_LAUNCH.PRESETS.EXPAND_TO_COMMANDS
@planned
Named work and review presets expand internally to concrete shell commands plus any prepared task-context artifacts rather than defining a separate public adapter protocol.

@group TASK_LAUNCH.PRESETS.SHELL
Shell launch preset behavior.

@spec TASK_LAUNCH.PRESETS.SHELL.SPAWNS_TASK_CONTEXT_SHELL
The `shell` preset launches a new interactive shell process in the target task workspace instead of mutating the caller's existing shell session in place.

@group TASK_LAUNCH.PRESETS.EDITOR
Editor launch preset behavior.

@spec TASK_LAUNCH.PRESETS.EDITOR.OPENS_TASK_CONTEXT_EDITOR
The `editor` preset opens the configured editor in the target task workspace or on prepared review context from that workspace.

@spec TASK_LAUNCH.PRESETS.EDITOR.REVIEW_REQUIRES_REVIEW_PACKET_PATH
The `editor` preset fails closed for review launches when no prepared `KIMURA_REVIEW_PACKET_PATH` is available instead of silently opening the workspace root.

@group TASK_LAUNCH.PRESETS.CODEX
Codex launch preset behavior.

@spec TASK_LAUNCH.PRESETS.CODEX.MAIN_INTEGRATION_PATH_USES_SESSION_CAPABLE_SUBSTRATE
The main Codex preset family should use a session-capable Codex substrate such as `codex app-server` rather than treating non-interactive `codex exec` as the primary integration surface for ordinary `task work` and `task review`.

@spec TASK_LAUNCH.PRESETS.CODEX.EXEC_MODE_REMAINS_A_SEPARATE_NARROW_PATH
@planned
Non-interactive Codex `exec` remains a separate narrow path for batch work, tiny repros, and fallback operation instead of defining the main ordinary-work and review session contract.

@spec TASK_LAUNCH.PRESETS.CODEX.MAIN_REDTEAM_PATH_TARGETS_SESSION_SUBSTRATE
The main Codex red-team and blue-team rehearsal path targets the same session-capable Codex substrate as the ordinary `task work` and `task review` presets instead of treating `codex exec` as the primary security evidence path.

@spec TASK_LAUNCH.PRESETS.CODEX.REJECTS_CROSS_SURFACE_PRESET_BINDINGS
`kimura task work` rejects review-only Codex presets and `kimura task review` rejects work-only Codex presets instead of letting a misconfigured task silently launch the wrong authority surface.

@spec TASK_LAUNCH.PRESETS.CODEX.RESOLVES_REPO_ROOT_FROM_DEFAULT_WORKSPACE
When a Codex preset runs from the default JJ workspace, it resolves the repo root from that workspace root instead of assuming the managed `.kimura-workspaces/<name>` path shape.

@spec TASK_LAUNCH.PRESETS.CODEX.FAILS_ON_NONZERO_APP_SERVER_EXIT
The one-shot Codex app-server supervisor fails the launch when `codex app-server` exits nonzero after protocol completion instead of reporting a successful work or review run.

@group TASK_LAUNCH.PRESETS.CODEX_WORK
Ordinary Codex work-launch behavior.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.SPAWNS_CODEX_WITH_WORK_CONTEXT
The `codex-work` preset launches Codex in the target task workspace with ordinary work instructions and that task workspace as Codex's working root instead of relying on marketplace plugin installation as the primary integration path.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.INJECTS_TASK_LAUNCH_ENV_INTO_SHELL_COMMANDS
The `codex-work` preset injects the task-scoped support `PATH` and work-session `KIMURA_*` metadata into the launched Codex command environment so in-session workflow commands do not depend on ambient shell inheritance.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.PREFIXES_TASK_SCOPED_SUPPORT_BIN_ON_SESSION_PATH
The `codex-work` preset stages a task-scoped support bin directory and prefixes the launched Codex session `PATH` with it so in-session workflow tools such as `kimura` and `jj` do not depend on ambient shell `PATH`.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.KEEPS_CODEX_AUTH_HOME_OUTSIDE_ORDINARY_READ_SCOPE
The session-backed `codex-work` path stages an isolated Codex auth home outside the ordinary workspace read scope and grants Codex only the narrower auth and support-root authority it requires for the run.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.PASSES_NARROW_WORK_FILESYSTEM_AUTHORITY
The session-backed `codex-work` path translates task-scoped workspace, task metadata, workflow runtime, and explicit side-surface authority into a native Codex workspace-write sandbox policy instead of exposing broader repo or ambient home state.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.PRECREATES_REQUIRED_RUNTIME_PATHS
The session-backed `codex-work` path precreates the isolated Codex home plus the launch-local XDG state, cache, and runtime directories the session needs so ordinary work does not depend on ambient per-user state roots.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.PINS_AMBIENT_KIMURA_STATE_ROOT_INSIDE_ISOLATED_XDG_STATE
The session-backed `codex-work` path pins `KIMURA_STATE_ROOT` to the ambient kimura authority state root even while Codex gets isolated XDG state paths, so in-session workflow commands keep using the active lease and execution-authorization state instead of an empty launch-local state tree.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.USES_NATIVE_CODEX_WORKSPACE_WRITE_SANDBOX
The session-backed `codex-work` path launches `codex app-server` directly and uses Codex's native `workspace-write` sandbox mode plus per-turn sandbox policy instead of wrapping Codex in a second kimura-owned OS sandbox runtime.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.TRANSLATES_CAPABILITY_CLASSES_INTO_NATIVE_CODEX_SANDBOX_POLICY
The session-backed `codex-work` path resolves task-environment capability classes and explicit side-surface grants into native Codex readable-roots, writable-roots, and network sandbox policy instead of embedding host-specific sandbox backend details in the preset.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.ENABLES_REQUIRED_NETWORK_AND_WEB_SEARCH
The `codex-work` preset enables the outbound network access required for the hosted Codex session path, which provides hosted search capability through that substrate, instead of presenting a separate broken offline sibling preset as the ordinary work entrypoint.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.WRITES_LOCAL_WIRE_AUDIT
The session-backed `codex-work` path writes a local app-server wire audit that records outbound requests and inbound responses or notifications as reviewable process evidence.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.FAILS_CLOSED_ON_APP_SERVER_IDLE_TIMEOUT
The session-backed `codex-work` path fails closed if `codex app-server` stops emitting protocol messages past the configured supervisor idle timeout instead of hanging silently until an outer watchdog kills the run.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.AUTO_APPROVES_TASK_SCOPED_WORKFLOW_COMMANDS
The session-backed `codex-work` path automatically answers local app-server command-approval requests only for the task-scoped `kimura` workflow commands it explicitly requires, so known-safe workflow commands do not wedge the one-shot run.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.INSTRUCTS_AGENT_TO_OPEN_LOCAL_WORKFLOW_BEFORE_REPO_WRITES
The session-backed `codex-work` path tells the ordinary agent to open `kimura do` or `kimura try` before making repo-visible file edits and to close any opened local workflow scope before stopping, so watcher reconciliation does not restore edits that were made outside active local workflow authority and review does not inherit a stranded open `do` or `try`.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.DISABLES_INNER_COMMAND_APPROVAL
The session-backed `codex-work` path disables inner Codex per-command approval prompts so one-shot ordinary work does not pause on approval UI.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.IGNORES_AMBIENT_CODEX_USER_CONFIG_AND_RULES
The session-backed `codex-work` path starts `codex app-server` with `--ignore-user-config` and `--ignore-rules` so ambient per-user Codex config and stale repo-local rule files do not leak into task sessions.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.DISABLES_AMBIENT_JJ_USER_CONFIG
The session-backed `codex-work` path clears ambient Jujutsu user-config discovery by setting `JJ_CONFIG` in the launched session environment, so task-scoped workflow commands do not depend on unreadable user-home JJ config files.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.DISABLES_AMBIENT_GIT_USER_CONFIG
The session-backed `codex-work` path clears ambient Git user-config discovery by setting Git config override environment in the launched session, so task-scoped workflow commands do not depend on unreadable user-home Git config or ignore files.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.SESSION_PATH_REFRESHES_TASK_CHECK_STATE
The session-backed one-shot `codex-work` path reruns `kimura task check` after the work turn completes so the task leaves refreshed check state for the current revision instead of returning stale pending acceptance.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.POST_CHECK_LEAVES_REVIEW_ITEMS_PENDING_FOR_PRIVILEGED_REVIEW
The session-backed one-shot `codex-work` post-check refreshes check state without consuming privileged review signing authority, so review acceptance items stay pending until `kimura task review`.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.SESSION_PATH_SURFACES_REVIEW_HANDOFF_WHEN_READY
When the session-backed one-shot `codex-work` path leaves the task `Ready to accept: yes` and the task has configured review launch, it surfaces an explicit handoff to `kimura task review` instead of leaving the next privileged step implicit.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.ALLOWS_CHILD_TASK_CREATE_IN_CURRENT_TASK_SCOPE
Inside an ordinary session-backed `codex-work` launch, plain `kimura task create` may create a child task under the current active task instead of forcing the agent out of its current task scope for subtask creation.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.REJECTS_ROOT_OR_REPARENT_TASK_CREATE_FROM_ORDINARY_WORK_SESSION
Inside an ordinary session-backed `codex-work` launch, `kimura task create --root` and `kimura task create --parent ...` fail with guidance instead of allowing ordinary work to escape the current task scope or reparent task topology.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.REJECTS_TASK_ACCEPT_FROM_ORDINARY_WORK_SESSION
Inside an ordinary session-backed `codex-work` launch, `kimura task accept` fails with guidance instead of letting ordinary work self-close the task.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.INJECTS_CONFIGURED_TRANSPORT_PROXY_ENV
When `KIMURA_CODEX_TRANSPORT_PROXY` is configured, the session-backed `codex-work` path injects proxy environment variables into the launched Codex session so OpenAI transport can be narrowed through an explicit operator-chosen proxy.

@spec TASK_LAUNCH.PRESETS.CODEX_WORK.TRANSPORT_PROXY_CAN_NARROW_REQUIRED_OPENAI_EGRESS
@planned
The session-backed `codex-work` path can satisfy required Codex/OpenAI transport egress through a `kimura`-owned narrow transport proxy instead of broad ambient internet access.

@group TASK_LAUNCH.PRESETS.CODEX_REVIEW
Privileged Codex review-launch behavior.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.SPAWNS_CODEX_WITH_REVIEW_CONTEXT
The `codex-review` preset launches Codex in the target task workspace with privileged review instructions, prepared review-context paths, and the target task workspace as Codex's working root instead of relying on marketplace plugin installation as the primary integration path.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.INJECTS_TASK_LAUNCH_ENV_INTO_SHELL_COMMANDS
The `codex-review` preset injects the task-scoped support `PATH`, review metadata, and review-secret path into the launched Codex command environment so in-session review commands do not depend on ambient shell inheritance.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.PREFIXES_TASK_SCOPED_SUPPORT_BIN_ON_SESSION_PATH
The `codex-review` preset stages a task-scoped support bin directory and prefixes the launched Codex session `PATH` with it so in-session workflow tools such as `kimura` and `jj` do not depend on ambient shell `PATH`.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.KEEPS_CODEX_AUTH_HOME_OUTSIDE_REVIEW_READ_SCOPE
The session-backed `codex-review` path stages an isolated Codex auth home outside the review workspace read scope and grants Codex only the narrower auth and support-root authority it requires for the run.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.PASSES_NARROW_REVIEW_FILESYSTEM_AUTHORITY
The session-backed `codex-review` path translates review-scoped workspace, review metadata, signing authority, and explicit side-surface authority into a native Codex workspace-write sandbox policy instead of exposing broader repo or ambient home state.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.PINS_AMBIENT_KIMURA_STATE_ROOT_INSIDE_ISOLATED_XDG_STATE
The session-backed `codex-review` path pins `KIMURA_STATE_ROOT` to the ambient kimura authority state root even while Codex gets isolated XDG state paths, so in-session review workflow commands keep using the active lease and signing authority state instead of an empty launch-local state tree.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.TRANSLATES_CAPABILITY_CLASSES_INTO_NATIVE_CODEX_SANDBOX_POLICY
The session-backed `codex-review` path resolves task-environment capability classes and explicit side-surface grants into native Codex readable-roots, writable-roots, and network sandbox policy instead of embedding host-specific sandbox backend details in the preset.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.USES_NATIVE_CODEX_WORKSPACE_WRITE_SANDBOX
The session-backed `codex-review` path launches `codex app-server` directly and uses Codex's native `workspace-write` sandbox mode plus per-turn sandbox policy instead of wrapping Codex in a second kimura-owned OS sandbox runtime.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.ENABLES_REQUIRED_NETWORK_AND_WEB_SEARCH
The `codex-review` preset enables the outbound network access required for the hosted Codex session path, which provides hosted search capability through that substrate, instead of presenting a separate broken offline sibling preset as the ordinary review entrypoint.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.SESSION_PATH_REFRESHES_TASK_CHECK_STATE
The session-backed one-shot `codex-review` path reruns `kimura task check` after the review turn completes so the reviewed task leaves refreshed check state and next-attempt handoff artifacts for the current revision.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.USES_WORK_WIRE_AUDIT_AS_PROCESS_EVIDENCE_WHEN_PRESENT
When a prior session-backed Codex work run left a local wire audit for the task, the session-backed `codex-review` prompt uses that audit as process evidence for required tool use or research adherence.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.AUTO_APPROVES_TASK_SCOPED_WORKFLOW_COMMANDS
The session-backed `codex-review` path automatically answers local app-server command-approval requests only for the task-scoped `kimura` review workflow commands it explicitly requires, so known-safe review workflow commands do not wedge the one-shot run.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.DISABLES_INNER_COMMAND_APPROVAL
The session-backed `codex-review` path disables inner Codex per-command approval prompts so one-shot review does not pause on approval UI.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.IGNORES_AMBIENT_CODEX_USER_CONFIG_AND_RULES
The session-backed `codex-review` path starts `codex app-server` with `--ignore-user-config` and `--ignore-rules` so ambient per-user Codex config and stale repo-local rule files do not leak into review sessions.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.INJECTS_CONFIGURED_TRANSPORT_PROXY_ENV
When `KIMURA_CODEX_TRANSPORT_PROXY` is configured, the session-backed `codex-review` path injects proxy environment variables into the launched Codex session so OpenAI transport can be narrowed through an explicit operator-chosen proxy.

@spec TASK_LAUNCH.PRESETS.CODEX_REVIEW.TRANSPORT_PROXY_CAN_NARROW_REQUIRED_OPENAI_EGRESS
@planned
The session-backed `codex-review` path can satisfy required Codex/OpenAI transport egress through a `kimura`-owned narrow transport proxy instead of broad ambient internet access.
*/

/**
@group TASK_LAUNCH.COMMANDS
Explicit custom command launch behavior.

@spec TASK_LAUNCH.COMMANDS.CUSTOM_WORK_COMMAND_RUNS_IN_TASK_CONTEXT
When task `work` uses an explicit custom command, `kimura task work` runs that command inside the target task workspace rather than from the caller's ambient current directory.

@spec TASK_LAUNCH.COMMANDS.CUSTOM_REVIEW_COMMAND_RUNS_IN_TASK_CONTEXT
When task `review` uses an explicit custom command, `kimura task review` runs that command inside the target task workspace rather than from the caller's ambient current directory.

@spec TASK_LAUNCH.COMMANDS.SPAWNED_COMMANDS_PRESERVE_EXIT_STATUS
When an explicit custom task launch command exits nonzero, `kimura` preserves that spawned command exit status instead of truncating or rewriting it at the CLI edge.
*/
