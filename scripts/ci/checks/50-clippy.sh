#!/usr/bin/env bash
# desc: Clippy with warnings as errors, all targets and features
# group: build
# mirrors: ci.yml: check / Run Clippy
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need cargo "https://rustup.rs"
ci_step "cargo clippy" cargo clippy --workspace --all-targets --all-features -- -D warnings

ci_done
