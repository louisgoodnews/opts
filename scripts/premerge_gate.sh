#!/usr/bin/env bash
# Pre-merge gate (M-0177): Clippy and Rustdoc with `-D warnings` on the HEAD tree. Run it before any
# merge into `master`; it exits non-zero when either fails. A fast-forward merge skips the commit hook.
#
# It checks HEAD, so it refuses to run when tracked files have uncommitted changes.
# Usage: scripts/premerge_gate.sh
set -uo pipefail

ROOT_DIR="$(git rev-parse --show-toplevel)"
cd "$ROOT_DIR" || exit 2

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
    echo >&2 "premerge gate: tracked files have uncommitted changes; commit or discard them first (the gate checks HEAD)."
    exit 2
fi
# Every cargo call goes through the build lock (CLAUDE.md section 4).
PYTHON="$(command -v python3 || command -v python)" || { echo >&2 "premerge gate: Python 3 not found."; exit 2; }
CARGO=("$PYTHON" scripts/locked.py cargo)

echo "premerge gate: clippy on $(git rev-parse --short HEAD)"
"${CARGO[@]}" clippy --workspace --all-targets --all-features -- -D warnings || exit $?
echo "premerge gate: rustdoc on $(git rev-parse --short HEAD)"
RUSTDOCFLAGS="-D warnings" exec "${CARGO[@]}" doc --workspace --no-deps
