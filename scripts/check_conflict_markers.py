"""Refuse commits that contain git merge-conflict markers.

A merge that stops with conflicts leaves `<<<<<<< name`, `=======` and `>>>>>>> name` lines
in the files. A file is flagged when it has an opening or closing marker line, or a bare
`=======` line together with an opening marker. A Markdown setext underline (`=======`
alone under a heading) is therefore not flagged.

Usage:
    python3 scripts/check_conflict_markers.py            # staged files (used by the hook)
    python3 scripts/check_conflict_markers.py FILE ...   # named files (for tests)
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

OPEN = re.compile(r"^<<<<<<< \S", re.MULTILINE)
CLOSE = re.compile(r"^>>>>>>> \S", re.MULTILINE)
SEPARATOR = re.compile(r"^=======$", re.MULTILINE)


def has_markers(text: str) -> bool:
    """Return True when the text holds a complete or half conflict block."""
    return bool(OPEN.search(text) or CLOSE.search(text) or (SEPARATOR.search(text) and OPEN.search(text)))


def staged_paths() -> list[str]:
    out = subprocess.run(
        ["git", "diff", "--cached", "--name-only", "--diff-filter=AM", "-z"],
        check=True, capture_output=True,
    ).stdout.decode("utf-8", "replace")
    return [p for p in out.split("\0") if p]


def staged_text(path: str) -> str | None:
    raw = subprocess.run(["git", "show", f":{path}"], capture_output=True).stdout
    if b"\0" in raw:
        return None  # binary
    return raw.decode("utf-8", "replace")


def main(argv: list[str]) -> int:
    findings: list[str] = []
    if argv:
        for name in argv:
            text = Path(name).read_text(encoding="utf-8", errors="replace")
            if has_markers(text):
                findings.append(name)
    else:
        for path in staged_paths():
            text = staged_text(path)
            if text is not None and has_markers(text):
                findings.append(path)
    if findings:
        print("conflict markers found in:", file=sys.stderr)
        for f in findings:
            print(f"  {f}", file=sys.stderr)
        return 1
    print("no conflict markers")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
