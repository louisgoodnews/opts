#!/usr/bin/env bash
# desc: Compilation of all targets with default features
# group: build
# mirrors: ci.yml: check / Check compilation
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need cargo "https://rustup.rs"
ci_step "cargo check" cargo check --workspace --all-targets

ci_done
