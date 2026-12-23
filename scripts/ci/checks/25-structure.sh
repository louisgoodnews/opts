#!/usr/bin/env bash
# desc: File and function limits, OMSI boundary
# group: fast
# mirrors: ci.yml: docs-links (ratchets), check / Size report
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need python3 "your system's package manager"
ci_step "structure ratchets" python3 scripts/structure_audit.py check
ci_step "OMSI boundary" python3 scripts/omsi_uses.py --check
ci_step "size report" python3 scripts/size_check.py

ci_done
