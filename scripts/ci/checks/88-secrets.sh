#!/usr/bin/env bash
# desc: Secrets in the git history (gitleaks)
# group: extra
# mirrors: local only
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need gitleaks "https://github.com/gitleaks/gitleaks"
ci_step "gitleaks" gitleaks git --no-banner --redact

ci_done
