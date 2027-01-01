#!/usr/bin/env python3
"""Roadmap hash ratchet (OPTS-129, decision 0032, step 1): a checked roadmap line (`- [x] `) in
`ROADMAP.md` or `docs/src/roadmap/**/*.md` must cite a commit git resolves. Lines that do not yet
do are recorded once in `docs/dev/roadmap-hash-baseline.txt` (one `path<TAB>line` per line). The
baseline only shrinks: a new unhashed line fails (H02), and a baselined line that now has a hash, or
is gone, must leave the baseline (H03). `--write-roadmap-baseline` (in `roadmap_audit.py`) rewrites
the baseline without the lines that now have a hash; it never adds a line.
"""
import re
from collections import Counter
from pathlib import Path

from commit_hash import HEX_TOKEN, has_commit_hash, resolved_commits

CHECKED = re.compile(r"^- \[x\] ")
BASELINE = "docs/dev/roadmap-hash-baseline.txt"
HEADER = ("# Roadmap hash baseline (OPTS-129, decision 0032): checked roadmap lines with no commit hash\n"
          "# git resolves. Shrink only: `python3 scripts/roadmap_audit.py --write-roadmap-baseline`.\n")

Entry = tuple[str, str]  # (path relative to the repository root, the line's text)


def roadmap_files(root: Path) -> list[Path]:
    return [root / "ROADMAP.md"] + sorted((root / "docs/src/roadmap").glob("**/*.md"))


def checked_lines(root: Path) -> list[Entry]:
    """Every checked roadmap line as `(path, line)`."""
    out: list[Entry] = []
    for path in roadmap_files(root):
        rel = path.relative_to(root).as_posix()
        out += [(rel, l) for l in path.read_text(encoding="utf-8").splitlines() if CHECKED.match(l)]
    return out


def unhashed(entries: list[Entry], root: Path) -> list[Entry]:
    """The entries that cite no commit hash git resolves (the H01 rule of the board)."""
    tokens = sorted({t for _, l in entries for t in HEX_TOKEN.findall(l)})
    ok = resolved_commits(tokens, root)
    return [(p, l) for p, l in entries if not has_commit_hash(l, ok)]


def read_baseline(path: Path) -> Counter:
    """The baseline as a multiset of entries; a missing file is an empty baseline."""
    if not path.exists():
        return Counter()
    keys = [l for l in path.read_text(encoding="utf-8").splitlines() if l.strip() and not l.startswith("#")]
    return Counter(tuple(k.split("\t", 1)) for k in keys)


def compare(now: list[Entry], baseline: Counter) -> tuple[list[Entry], list[Entry]]:
    """`(new, stale)`: unhashed entries the baseline does not list, and baseline entries that are
    no longer unhashed (now hashed, or gone). Both sorted."""
    current = Counter(now)
    return (sorted((current - baseline).elements()), sorted((baseline - current).elements()))


def write_baseline(root: Path) -> tuple[int, int]:
    """Rewrite the baseline as the baseline intersected with the current unhashed lines (it never
    grows). With no baseline yet, record the current unhashed lines. Returns `(kept, refused)`,
    where `refused` counts the new unhashed lines that were left out."""
    path = root / BASELINE
    now = Counter(unhashed(checked_lines(root), root))
    if path.exists():
        base = read_baseline(path)
        kept = base & now
        refused = sum((now - base).values())
    else:
        kept, refused = now, 0
    lines = sorted(f"{p}\t{l}" for p, l in kept.elements())
    path.write_text(HEADER + "".join(l + "\n" for l in lines), encoding="utf-8")
    return len(lines), refused
