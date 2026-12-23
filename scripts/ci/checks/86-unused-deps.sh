#!/usr/bin/env bash
# desc: Unused dependencies (cargo-machete)
# group: extra
# mirrors: local only
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need cargo-machete "cargo install --locked cargo-machete"
ci_step "cargo machete" cargo machete

ci_done
