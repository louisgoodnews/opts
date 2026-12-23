#!/usr/bin/env bash
# desc: Known vulnerabilities in dependencies (needs network)
# group: extra
# mirrors: local only
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need cargo-deny "cargo install --locked cargo-deny"
ci_step "advisories" cargo deny check advisories

ci_done
