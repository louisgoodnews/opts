#!/usr/bin/env bash
# desc: Conflict markers and whitespace errors in tracked files
# group: fast
# mirrors: local only
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need git "https://git-scm.com"
# Same marker lines as scripts/check_conflict_markers.py, which reads staged files only.
no_markers() { ! git grep -nIE '^(<{7}|>{7}) [^ ]'; }
ci_step "conflict markers" no_markers
# Only what this branch changes: older files are not held to it.
base=$(git merge-base HEAD "${CI_BASE:-origin/master}" 2>/dev/null || true)
if [ -n "$base" ]; then
    ci_step "whitespace errors since ${base:0:8}" git diff --check "$base"
else
    ci_log "note: no merge base with ${CI_BASE:-origin/master}; whitespace check not run"
fi

ci_done
