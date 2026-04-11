#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
CLI_MANIFEST="${REPO_ROOT}/src/cli/Cargo.toml"

log() {
  printf '\n[%s] %s\n' "$(date '+%H:%M:%S')" "$*"
}

fail() {
  printf 'smoke failure: %s\n' "$*" >&2
  exit 1
}

assert_contains() {
  local haystack="$1"
  local needle="$2"
  if [[ "${haystack}" != *"${needle}"* ]]; then
    fail "expected output to contain: ${needle}"
  fi
}

assert_equals() {
  local actual="$1"
  local expected="$2"
  if [[ "${actual}" != "${expected}" ]]; then
    fail "expected '${expected}' but got '${actual}'"
  fi
}

run_cli() {
  mise exec rust@stable -- cargo run --manifest-path "${CLI_MANIFEST}" -- "$@"
}

log "building rust CLI"
mise exec rust@stable -- cargo build --manifest-path "${CLI_MANIFEST}"

TMP_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/tjj-smoke.XXXXXX")"
cleanup() {
  rm -rf "${TMP_ROOT}"
}
trap cleanup EXIT

log "using temp repo ${TMP_ROOT}"
cd "${TMP_ROOT}"
export XDG_STATE_HOME="${TMP_ROOT}/.tmp/xdg-state"
mkdir -p "${XDG_STATE_HOME}/tjj"
printf 'smoke-signoff-secret\n' > "${XDG_STATE_HOME}/tjj/signoff-secret"

help_output="$(run_cli --help 2>&1)"
assert_contains "${help_output}" "Usage: tjj <COMMAND>"

log "initializing jj repo"
init_output="$(run_cli init --vcs jj 2>&1)"
assert_contains "${init_output}" "Initialized tjj repo:"
assert_contains "${init_output}" "VCS: created new colocated jj repo"

log "verifying template flows"
template_list_output="$(run_cli template list 2>&1)"
assert_contains "${template_list_output}" "default (default)"

template_create_output="$(run_cli template create review 2>&1)"
assert_contains "${template_create_output}" ".tjj/templates/review.toml"

template_show_output="$(run_cli template show review 2>&1)"
assert_contains "${template_show_output}" ".tjj/templates/review.toml"

log "verifying task lifecycle"
task_create_output="$(run_cli task create first smoke task 2>&1)"
assert_contains "${task_create_output}" "Created task 1: first smoke task"

task_start_output="$(run_cli task start 1 2>&1)"
assert_contains "${task_start_output}" "Started task 1 in workspace"
assert_contains "${task_start_output}" "Execution brief"

task_status_output="$(run_cli task status 2>&1)"
assert_contains "${task_status_output}" "Active task: 1"

log "verifying current try promotion"
try_output="$(run_cli try speculative path 2>&1)"
assert_contains "${try_output}" "Active local mode: try"

echo "current try" > trial.txt
do_output="$(run_cli do --this 2>&1)"
assert_contains "${do_output}" "Promoted current try into active do"
assert_contains "${do_output}" "Local retrieval packet"
assert_equals "$(cat trial.txt)" "current try"

done_output="$(run_cli done 2>&1)"
assert_contains "${done_output}" "Closed active do"
assert_contains "${done_output}" "Recorded do checkpoint"
assert_contains "${done_output}" "Active do lease: no"

log "verifying archived try promotion"
first_archived_try_output="$(run_cli try archived alpha 2>&1)"
assert_contains "${first_archived_try_output}" "Started try set"
echo "alpha try" > trial.txt

second_archived_try_output="$(run_cli try archived beta 2>&1)"
assert_contains "${second_archived_try_output}" "Archived try: 1"
assert_contains "${second_archived_try_output}" "Change:"
assert_contains "${second_archived_try_output}" "Active local mode: try"
echo "beta try" > trial.txt

archived_do_output="$(run_cli do --try 1 2>&1)"
assert_contains "${archived_do_output}" "Promoted archived try into active do"
assert_contains "${archived_do_output}" "Local retrieval packet"
assert_contains "${archived_do_output}" "Active local mode: do"
assert_equals "$(cat trial.txt)" "alpha try"

archived_done_output="$(run_cli done 2>&1)"
assert_contains "${archived_done_output}" "Closed active do"
assert_contains "${archived_done_output}" "Recorded do checkpoint"

second_task_output="$(run_cli task create second smoke task --no-parent 2>&1)"
assert_contains "${second_task_output}" "Created task 2: second smoke task"

cancel_output="$(run_cli task cancel 2 --no-archive 2>&1)"
assert_contains "${cancel_output}" "Task cancel result: 2"
assert_contains "${cancel_output}" "Deleted: yes"

log "verifying check review and signoff flows"
cat > .tjj/templates/review-contract.toml <<'EOF'
description = "reviewed smoke contract"
planned_work = ["ship a reviewed change"]

[context]
refs = ["README.md"]
guidance = ["confirm smoke review packet content"]

[[acceptance]]
id = "check"
type = "check"
description = "smoke check"
command = "printf smoke-check"

[[acceptance]]
id = "review"
type = "review"
description = "smoke review"
reviewer_profile = "spark-reviewer"
EOF

third_task_output="$(run_cli task create --template review-contract reviewed smoke task --no-parent 2>&1)"
assert_contains "${third_task_output}" "Created task 3: reviewed smoke task"

third_start_output="$(run_cli task start 3 2>&1)"
assert_contains "${third_start_output}" "Started task 3 in workspace"

check_output="$(run_cli task check 3 2>&1)"
assert_contains "${check_output}" "Task check result: 3"
assert_contains "${check_output}" "- passed: check"

blocked_close_output="$(run_cli task close 3 2>&1 || true)"
assert_contains "${blocked_close_output}" "Closed: no"
assert_contains "${blocked_close_output}" "Missing reviews:"
assert_contains "${blocked_close_output}" "- review"
assert_contains "${blocked_close_output}" "Task review packet: 3"

review_output="$(run_cli task review 3 review 2>&1)"
assert_contains "${review_output}" "Task review packet: 3"
assert_contains "${review_output}" "Review: review"
assert_contains "${review_output}" "Reviewed refs:"

signoff_output="$(run_cli task signoff 3 review --summary 'smoke signoff ok' 2>&1)"
assert_contains "${signoff_output}" "Task signoff result: 3"
assert_contains "${signoff_output}" "Verdict: pass"
assert_contains "${signoff_output}" "Artifact: "

close_reviewed_output="$(run_cli task close 3 --note 'reviewed close' 2>&1)"
assert_contains "${close_reviewed_output}" "Closed: yes"
assert_contains "${close_reviewed_output}" "- passed: check"

log "verifying watch flows"
printf 'base watched\n' > watched.txt
jj file track watched.txt >/dev/null
jj describe -m "smoke baseline" >/dev/null
jj new >/dev/null

watch_add_output="$(run_cli watch add watched.txt 2>&1)"
assert_contains "${watch_add_output}" "Protected watch scopes:"
assert_contains "${watch_add_output}" "- watched.txt"

watch_start_output="$(run_cli watch start --poll-ms 50 2>&1)"
assert_contains "${watch_start_output}" "Started watcher for workspace"
assert_contains "${watch_start_output}" "Watcher running: yes"

printf 'unauthorized watched\n' > watched.txt
printf 'unprotected note\n' > notes.txt
for _ in $(seq 1 50); do
  if [[ "$(cat watched.txt)" == "base watched" ]]; then
    break
  fi
  sleep 0.1
done
assert_equals "$(cat watched.txt)" "base watched"
assert_equals "$(cat notes.txt)" "unprotected note"

watch_status_output="$(run_cli watch status 2>&1)"
assert_contains "${watch_status_output}" "Watcher running: yes"
assert_contains "${watch_status_output}" "Last restore paths: watched.txt"

watch_remove_output="$(run_cli watch remove watched.txt 2>&1)"
assert_contains "${watch_remove_output}" "- (none)"

watch_stop_output="$(run_cli watch stop 2>&1)"
assert_contains "${watch_stop_output}" "Stopped watcher for workspace"
assert_contains "${watch_stop_output}" "Watcher running: no"

log "smoke checks passed"
