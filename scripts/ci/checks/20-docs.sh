#!/usr/bin/env bash
# desc: Links, roadmap copies, roadmap audit and crate graph
# group: fast
# mirrors: ci.yml: docs-links
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need python3 "your system's package manager"
if [ "$(git rev-parse --is-shallow-repository)" = "true" ]; then
    ci_log "note: shallow clone; the roadmap audit cannot resolve older hashes (git fetch --unshallow)"
fi
ci_step "relative links" python3 scripts/check_links.py
ci_step "roadmap copies" python3 scripts/gen_roadmap_copy.py --check
ci_step "roadmap audit" python3 scripts/roadmap_audit.py --check
ci_step "crate graph" python3 scripts/crate_graph.py --check

ci_done
