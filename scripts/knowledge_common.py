#!/usr/bin/env python3
"""Helpers shared by scripts/knowledge_check.py and scripts/knowledge_check_fields.py (stdlib only).

Nothing here reports a finding; the checks are in the two modules that import this one.
"""
import glob
import os
import re

HUB = os.path.join("docs", "knowledge")


def rel_path(path: str, root: str) -> str:
    """The path below `root` with `/`, also on Windows: as the documents and git write it."""
    return os.path.relpath(path, root).replace(os.sep, "/")


def read(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        return fh.read()


def strip_fences(text):
    """Blank out fenced code blocks, keeping the line numbers of everything else."""
    return re.sub(r"```.*?```", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)


def slug(heading):
    """GitHub-style heading slug: lower case, punctuation dropped, spaces to hyphens."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def anchors(path):
    """Every anchor a `#fragment` link may name in the page: heading slugs and `<a id>` / `<a name>`."""
    text = strip_fences(read(path))
    seen, out = {}, set()
    for m in re.finditer(r"^#{1,6}\s+(.*?)\s*$", text, flags=re.M):
        base = slug(m.group(1))
        n = seen.get(base, 0)
        out.add(base if n == 0 else f"{base}-{n}")
        seen[base] = n + 1
    out.update(re.findall(r'<a\s+(?:name|id)="([^"]+)"', text))
    return out


def glossary_files(root):
    """The glossary files under docs/knowledge/glossary/, sorted."""
    return sorted(glob.glob(os.path.join(root, HUB, "glossary", "*.md")))


def glossary_entries(path):
    """Yield (title, line number, body lines) for each `###` entry; a level 1-3 heading ends it."""
    entries, cur = [], None
    for n, line in enumerate(strip_fences(read(path)).split("\n"), 1):
        if line.startswith("### "):
            cur = (line[4:].strip(), n, [])
            entries.append(cur)
        elif re.match(r"#{1,3} ", line):
            cur = None
        elif cur is not None:
            cur[2].append(line)
    return entries
