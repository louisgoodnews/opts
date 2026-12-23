#!/usr/bin/env python3
# desc: Conflict markers and whitespace errors in tracked files
# group: fast
# mirrors: local only
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

import os

ci.need("git", "https://git-scm.com")


def no_markers() -> int:
    """`git grep` exits 1 when nothing matches. Same markers as check_conflict_markers.py."""
    return {0: 1, 1: 0}.get(ci.run(["git", "grep", "-nIE", "^(<{7}|>{7}) [^ ]"]), 2)


ci.step("conflict markers", no_markers)
# Only what this branch changes: older files are not held to it.
upstream = os.environ.get("CI_BASE", "origin/master")
base = ci.output(["git", "merge-base", "HEAD", upstream])
if base:
    ci.step(f"whitespace errors since {base[:8]}", ["git", "diff", "--check", base])
else:
    ci.log(f"note: no merge base with {upstream}; whitespace check not run")

ci.done()
