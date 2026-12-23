#!/usr/bin/env bash
# desc: GitHub workflow files (actionlint)
# group: extra
# mirrors: local only
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need actionlint "https://github.com/rhysd/actionlint"
ci_step "actionlint" actionlint

ci_done
