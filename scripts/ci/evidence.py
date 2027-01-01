"""Hook evidence for the merge gate (OPTS-234).

The pre-commit hook (scripts/pre-commit) appends `<utc> tree=<tree> head=<HEAD> tests=<0|1> result=pass`
to `target/precommit-evidence/evidence.log` after its checks pass. The merge gate takes the result of
the modules in REUSABLE from such a line only when the tree of the gated commit is the same tree.
Any other tree runs the module. A line from a failed hook run is never written, so it never counts.
"""
from __future__ import annotations

import re
from pathlib import Path

import cilib

# Modules that the hook already runs on the index tree: format, Clippy and rustdoc (OPTS-234).
REUSABLE = ("15-format", "50-clippy", "70-rustdoc")
_TREE = re.compile(r"\btree=([0-9a-f]{40,64})\b")


def evidence_file(root: Path) -> Path:
    """The evidence log of the worktree at `root`, where the hook ran."""
    return root / "target" / "precommit-evidence" / "evidence.log"


def tree_of(ref: str = "HEAD") -> str:
    """The tree hash of a commit, empty when it cannot be named."""
    return cilib.output(["git", "rev-parse", f"{ref}^{{tree}}"])


def covering_line(root: Path, tree: str) -> str:
    """The newest evidence line that passed for exactly this tree; '' when there is none."""
    path = evidence_file(root)
    if not tree or not path.is_file():
        return ""
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    hits = [line for line in lines if "result=pass" in line and (found := _TREE.search(line))
            and found.group(1) == tree]
    return f"{hits[-1]} ({evidence_file(root).as_posix()})" if hits else ""
