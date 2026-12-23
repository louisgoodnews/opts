# shellcheck shell=bash
# Helpers for the check modules in scripts/ci/checks/ (sourced, not run). See scripts/ci/README.md.
#
# Exit codes of a module: 0 pass, 77 skip (a tool is missing), anything else fail.

CI_ROOT="${CI_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"
export CI_ROOT
readonly CI_SKIP=77
CI_FAILED_STEPS=()

ci_log() { printf '[%s] %s\n' "$(date -u +%H:%M:%S)" "$*"; }

# ci_step <name> <command> [args...]: runs one command and logs the command, its exit code and its
# duration. A failure is remembered and the module goes on, so one run shows every failure.
ci_step() {
    local name=$1 start code
    shift
    ci_log "STEP  $name"
    ci_log "  cwd: $PWD"
    ci_log "  run: $(printf '%q ' "$@")"
    start=$SECONDS
    "$@"
    code=$?
    if [ "$code" -eq 0 ]; then
        ci_log "  ok   $name (exit 0, $((SECONDS - start)) s)"
    else
        ci_log "  FAIL $name (exit $code, $((SECONDS - start)) s)"
        CI_FAILED_STEPS+=("$name")
    fi
    return "$code"
}

# ci_need <tool> <install hint>: skips the whole module when the tool is not installed.
ci_need() {
    if ! command -v "$1" >/dev/null 2>&1; then
        ci_log "SKIP  $1 is not installed. Install: $2"
        exit "$CI_SKIP"
    fi
    ci_log "tool  $1: $("$1" --version 2>&1 | head -1)"
}

# ci_done: last line of every module. Fails when a step failed.
ci_done() {
    if [ "${#CI_FAILED_STEPS[@]}" -gt 0 ]; then
        ci_log "RESULT fail: ${CI_FAILED_STEPS[*]}"
        exit 1
    fi
    ci_log "RESULT pass"
    exit 0
}

cd "$CI_ROOT" || exit 1
