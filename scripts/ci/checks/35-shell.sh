#!/usr/bin/env bash
# desc: Shell script syntax
# group: fast
# mirrors: local only
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need bash "your system's package manager"
shebang_scripts() { git ls-files -co --exclude-standard '*.sh' scripts/pre-commit; }
while IFS= read -r script; do
    ci_step "syntax $script" bash -n "$script"
done < <(shebang_scripts)

ci_done
