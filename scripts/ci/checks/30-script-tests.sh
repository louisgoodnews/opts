#!/usr/bin/env bash
# desc: Tests of the project's own Python scripts
# group: fast
# mirrors: ci.yml: docs-links / test_structure_audit.py
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need python3 "your system's package manager"
for test in scripts/test_*.py; do
    ci_step "$test" python3 "$test"
done

ci_done
