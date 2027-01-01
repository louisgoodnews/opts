#!/usr/bin/env python3
"""The commit-hash rule shared by the board check (H01 of `roadmap_audit.py`, OPTS-025) and the
roadmap ratchet (`roadmap_hash_ratchet.py`, OPTS-129, decision 0032): a hex token counts only when
`git cat-file --batch-check` resolves it to a commit, so a tree, a blob or an invented hash fails.
"""
import re
import subprocess
from pathlib import Path

HEX_TOKEN = re.compile(r"(?<![0-9A-Za-z])[0-9a-f]{7,40}(?![0-9A-Za-z])")


def resolved_commits(tokens: list[str], root: Path) -> set[str]:
    """The tokens that git resolves to a commit in the repository at `root`."""
    if not tokens:
        return set()
    proc = subprocess.run(["git", "cat-file", "--batch-check"], cwd=root,
                          input="\n".join(tokens) + "\n", capture_output=True, text=True)
    answers = proc.stdout.splitlines()
    return {t for t, a in zip(tokens, answers) if a.split()[1:2] == ["commit"]}


def has_commit_hash(line: str, ok: set[str]) -> bool:
    """True when `line` cites a hash that is in `ok` (the set `resolved_commits` returned)."""
    return bool(ok.intersection(HEX_TOKEN.findall(line)))
