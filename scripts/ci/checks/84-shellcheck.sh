#!/usr/bin/env bash
# desc: Shell script lint (shellcheck)
# group: extra
# mirrors: local only
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need shellcheck "your system's package manager"
lint() { git ls-files -coz --exclude-standard '*.sh' scripts/pre-commit | xargs -0 shellcheck -x -S warning; }
ci_step "shellcheck" lint

ci_done
