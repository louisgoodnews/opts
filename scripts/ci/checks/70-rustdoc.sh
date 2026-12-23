#!/usr/bin/env bash
# desc: API documentation with warnings as errors
# group: build
# mirrors: ci.yml: check / Rustdoc without warnings
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need cargo "https://rustup.rs"
ci_step "cargo doc" env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

ci_done
