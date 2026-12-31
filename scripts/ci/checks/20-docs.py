#!/usr/bin/env python3
# desc: Links, roadmap copies, roadmap audit, planning files, board statuses and crate graph
# group: fast
# mirrors: ci.yml: docs-links
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("git", "https://git-scm.com")
if ci.output(["git", "rev-parse", "--is-shallow-repository"]) == "true":
    ci.log("note: shallow clone; the roadmap audit cannot resolve older hashes (git fetch --unshallow)")
ci.step("relative links", "python3 scripts/check_links.py")
ci.step("roadmap copies", "python3 scripts/gen_roadmap_copy.py --check")
ci.step("roadmap audit", "python3 scripts/roadmap_audit.py --check")
ci.step("planning files", "python3 scripts/planning/planning.py check")
ci.step("board statuses", "python3 scripts/planning/board_status.py check")
ci.step("crate graph", "python3 scripts/crate_graph.py --check")
ci.step("SDK size guard", "python3 scripts/sdk_size_check.py")

ci.done()
