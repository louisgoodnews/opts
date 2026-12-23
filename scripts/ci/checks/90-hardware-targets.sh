#!/usr/bin/env bash
# desc: Clippy of the hardware probe for the other platforms
# group: extra
# mirrors: ci.yml: hardware-targets
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need rustup "https://rustup.rs"
for target in x86_64-unknown-linux-musl aarch64-unknown-linux-gnu x86_64-pc-windows-msvc \
    aarch64-pc-windows-msvc aarch64-apple-darwin x86_64-apple-darwin; do
    if ! rustup target list --installed | grep -qx "$target"; then
        ci_log "SKIP  target $target is not installed. Install: rustup target add $target"
        [ "${#CI_FAILED_STEPS[@]}" -eq 0 ] && exit "$CI_SKIP"
        break
    fi
    ci_step "clippy $target" cargo clippy -p opts-hardware --all-targets --target "$target" -- -D warnings
done

ci_done
