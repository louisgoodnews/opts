#!/usr/bin/env bash
# desc: Dependency licences, bans and sources (cargo-deny)
# group: fast
# mirrors: ci.yml: check / Dependency license and ban check
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need cargo-deny "cargo install --locked cargo-deny"
ci_step "cargo deny" cargo deny check licenses bans sources

ci_done
