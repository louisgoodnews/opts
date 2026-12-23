#!/usr/bin/env bash
# desc: The full test suite; every failing binary is listed
# group: build
# mirrors: ci.yml: check / Run tests
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need cargo "https://rustup.rs"
ci_step "cargo test" cargo test --workspace --all-features --no-fail-fast

ci_done
