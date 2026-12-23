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
if ! command -v cargo-seq.sh >/dev/null 2>&1; then
    echo >&2 "premerge gate: cargo-seq.sh not found on PATH (CLAUDE.md section 4)."
    exit 2
fi

echo "premerge gate: clippy on $(git rev-parse --short HEAD)"
cargo-seq.sh clippy --workspace --all-targets --all-features -- -D warnings || exit $?
echo "premerge gate: rustdoc on $(git rev-parse --short HEAD)"
RUSTDOCFLAGS="-D warnings" exec cargo-seq.sh doc --workspace --no-deps
