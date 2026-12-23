#!/usr/bin/env bash
# desc: Cargo.lock matches the manifests
# group: fast
# mirrors: local only
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need cargo "https://rustup.rs"
locked() { cargo metadata --locked --format-version 1 >/dev/null; }
ci_step "cargo metadata --locked" locked

ci_done
