#!/usr/bin/env bash
# desc: The project book and the crate book
# group: build
# mirrors: deploy-docs.yml: build
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need mdbook "cargo install --locked mdbook"
# The crate book writes into docs/book/crates, and the main book wipes docs/book: keep this order.
ci_step "project book" mdbook build docs
ci_step "crate book" mdbook build docs/crates

ci_done
