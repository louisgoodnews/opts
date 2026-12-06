"""Check whether a commit's tree has a pre-commit evidence line (M-0177).

The pre-commit hook appends `<utc> tree=<tree> head=<head> tests=<0|1> result=pass` to
`target/precommit-evidence/evidence.log` after its last step passes. This script looks up the
tree SHA of a commit and reports whether a matching `result=pass` line exists. It proves the hook
ran on that tree; it does not prove the commit was not changed afterwards.

It is run by hand and is not part of the hook (the hook cannot see its own future commit).

Usage:
    python3 scripts/check_hook_evidence.py            # HEAD
    python3 scripts/check_hook_evidence.py <commit>   # any commit-ish

Exit codes: 0 evidence found, 1 no evidence for this tree, 2 bad commit or repository error.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
EVIDENCE = REPO / "target" / "precommit-evidence" / "evidence.log"


def git(*args: str) -> str:
    """Run git in the repository and return its stdout without the trailing newline."""
    result = subprocess.run(
        ["git", "-C", str(REPO), *args], capture_output=True, text=True, check=False
    )
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip() or f"git {' '.join(args)} failed")
    return result.stdout.strip()


def matching_lines(tree: str) -> list[str]:
    """Return the evidence lines that record a passing hook run on the given tree."""
    if not EVIDENCE.exists():
        return []
    wanted = f"tree={tree}"
    return [
        line
        for line in EVIDENCE.read_text(encoding="utf-8").splitlines()
        if wanted in line.split() and "result=pass" in line.split()
    ]


def main(argv: list[str]) -> int:
    """Check the commit given in argv (default HEAD) and print the result."""
    commit = argv[1] if len(argv) > 1 else "HEAD"
    try:
        tree = git("rev-parse", f"{commit}^{{tree}}")
        head = git("rev-parse", "--verify", f"{commit}^{{commit}}")
    except RuntimeError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    print(f"commit: {head}")
    print(f"tree:   {tree}")
    print(f"log:    {EVIDENCE}")
    lines = matching_lines(tree)
    if lines:
        print(f"evidence found ({len(lines)} pass line(s)); latest: {lines[-1]}")
        return 0
    print("no evidence for this tree")
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
