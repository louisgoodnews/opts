#!/usr/bin/env bash
# desc: Rust formatting (rustfmt)
# group: fast
# mirrors: ci.yml: check / Check formatting
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need cargo "https://rustup.rs"
ci_step "cargo fmt" cargo fmt --all -- --check

ci_done
