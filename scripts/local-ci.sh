#!/usr/bin/env bash
# OPTS local CI: runs the check modules in scripts/ci/checks/ and logs every command.
# What each module checks, and how to add one: scripts/ci/README.md.
#
# Usage: scripts/local-ci.sh [options]
#   (none)          the `fast` and `build` groups: what GitHub CI checks on Linux
#   --fast          only the `fast` group (nothing is compiled)
#   --all           also the `extra` group (more tools, network)
#   --only a,b      only these modules (name with or without its number, any group)
#   --skip a,b      leave these modules out
#   --fail-fast     stop after the first failing module
#   --strict        a skipped module fails the run
#   --list          print the modules and exit
#   -h, --help      print this help
#
# Exit code: 0 passed, 1 a module failed (or was skipped with --strict), 2 wrong usage.
# Logs: target/local-ci/<time>/<module>.log and summary.txt; target/local-ci/latest names the run.
set -uo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR" || exit 2
export CI_ROOT="$ROOT_DIR"
CHECKS_DIR="${CI_CHECKS_DIR:-scripts/ci/checks}" # the variables are for test_local_ci.py
LOG_ROOT="${CI_LOG_ROOT:-target/local-ci}"

GROUPS_ON="fast build" ONLY="" SKIP="" FAIL_FAST=0 STRICT=0 LIST=0

usage_error() { echo >&2 "local-ci: $1 (see --help)"; exit 2; }

while [ $# -gt 0 ]; do
    case "$1" in
        --fast) GROUPS_ON="fast" ;;
        --all) GROUPS_ON="fast build extra" ;;
        --only | --skip)
            [ -n "${2:-}" ] || usage_error "$1 needs a module name"
            if [ "$1" = "--only" ]; then ONLY="$2"; else SKIP="$2"; fi
            shift ;;
        --fail-fast) FAIL_FAST=1 ;;
        --strict) STRICT=1 ;;
        --list) LIST=1 ;;
        -h | --help) sed -n '2,/^set /p' "${BASH_SOURCE[0]}" | sed '$d; s/^# \{0,1\}//'; exit 0 ;;
        *) usage_error "unknown option $1" ;;
    esac
    shift
done

field() { sed -n "s/^# $2: //p" "$1" | head -1; }
in_list() { # in_list <module> <a,b>: matches `50-clippy` and `clippy`
    case ",$2," in *",$1,"* | *",${1#*-},"*) return 0 ;; *) return 1 ;; esac
}

ALL=()
for file in "$CHECKS_DIR"/*.sh; do [ -e "$file" ] && ALL+=("$(basename "$file" .sh)"); done
[ "${#ALL[@]}" -gt 0 ] || usage_error "no modules in $CHECKS_DIR"

# A misspelt name must not turn into a run that checks nothing and passes.
IFS=',' read -ra NAMED <<<"$ONLY,$SKIP"
for name in "${NAMED[@]}"; do
    [ -n "$name" ] || continue
    known=0
    for module in "${ALL[@]}"; do in_list "$module" "$name" && known=1; done
    [ "$known" -eq 1 ] || usage_error "no module named '$name'"
done

SELECTED=()
for module in "${ALL[@]}"; do
    group="$(field "$CHECKS_DIR/$module.sh" group)"
    if [ "$LIST" -eq 1 ]; then
        printf '%-20s %-6s %-62s %s\n' "$module" "$group" \
            "$(field "$CHECKS_DIR/$module.sh" desc)" "$(field "$CHECKS_DIR/$module.sh" mirrors)"
        continue
    fi
    if [ -n "$ONLY" ]; then
        in_list "$module" "$ONLY" || continue
    else
        case " $GROUPS_ON " in *" $group "*) ;; *) continue ;; esac
    fi
    [ -n "$SKIP" ] && in_list "$module" "$SKIP" && continue
    SELECTED+=("$module")
done
[ "$LIST" -eq 1 ] && exit 0
[ "${#SELECTED[@]}" -gt 0 ] || usage_error "the options leave no module to run"

RUN_DIR="$LOG_ROOT/$(date -u +%Y%m%dT%H%M%SZ)-$$"
mkdir -p "$RUN_DIR" || exit 2
echo "$RUN_DIR" >"$LOG_ROOT/latest"

{
    echo "=== OPTS local CI ==="
    echo "commit:   $(git rev-parse HEAD) ($(git rev-parse --abbrev-ref HEAD))"
    echo "changes:  $(git status --porcelain | wc -l | tr -d ' ') uncommitted path(s)"
    echo "started:  $(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "system:   $(uname -sm)"
    echo "rust:     $(rustc --version 2>/dev/null || echo 'not installed')"
    echo "modules:  ${SELECTED[*]}"
    echo "logs:     $RUN_DIR"
} | tee "$RUN_DIR/summary.txt"

ROWS=() FAILED=0 SKIPPED=0 RUN_START=$SECONDS index=0
for module in "${SELECTED[@]}"; do
    index=$((index + 1))
    file="$CHECKS_DIR/$module.sh"
    log="$RUN_DIR/$module.log"
    printf '\n=== [%d/%d] %s: %s ===\n' "$index" "${#SELECTED[@]}" "$module" "$(field "$file" desc)"
    start=$SECONDS
    bash "$file" 2>&1 | tee "$log"
    code=${PIPESTATUS[0]}
    case "$code" in
        0) result=pass ;;
        77) result=SKIP SKIPPED=$((SKIPPED + 1)) ;;
        *) result=FAIL FAILED=$((FAILED + 1)) ;;
    esac
    ROWS+=("$(printf '%-6s %-20s %5d s  %s' "$result" "$module" "$((SECONDS - start))" "$log")")
    [ "$result" = "FAIL" ] && [ "$FAIL_FAST" -eq 1 ] && break
done

VERDICT="PASSED" EXIT=0
if [ "$FAILED" -gt 0 ] || { [ "$STRICT" -eq 1 ] && [ "$SKIPPED" -gt 0 ]; }; then VERDICT="FAILED" EXIT=1; fi
{
    printf '\n=== Summary ===\n'
    printf '%s\n' "${ROWS[@]}"
    [ "$index" -lt "${#SELECTED[@]}" ] && echo "not run: ${SELECTED[*]:$index}"
    [ "$SKIPPED" -gt 0 ] && echo "$SKIPPED module(s) skipped: not checked. The log names the missing tool."
    echo "Local CI $VERDICT in $((SECONDS - RUN_START)) s: $FAILED failed, $SKIPPED skipped, commit $(git rev-parse --short HEAD)"
} | tee -a "$RUN_DIR/summary.txt"
exit "$EXIT"
