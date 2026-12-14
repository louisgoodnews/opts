#!/usr/bin/env python3
"""Entry checks for the glossary files (strategy 5.1, 5.4 and 7.1 items 2, 3 and 6; ISS-108).

Each finding starts with the name of its check, so a failure says which rule broke:
  field      an entry has no field table, or lacks a field of the strategy 5.1 template.
  homonym    an entry for a term that strategy 5.4 lists has no "Not to be confused with" line.
  code-home  a repository path in a Code home field (backticked, starting at a top-level name) does not exist.
  spec       a Spec link's #anchor names no heading or `<a id>` in its target page. Targets inside
             docs/knowledge are left to knowledge_check.py (its link check).
  fresh      a Verified date is older than the last commit to the Spec page or to an existing Code home
             path (`git log -1 --format=%cI -- <path>`, strategy 7.3). Without git: a note, no findings.

Shorthand in a Code home field (for example `plugin.rs` or `coords/` inside a crate) is not checked.
"""
import os
import re
import subprocess

from knowledge_common import HUB, anchors, glossary_entries, glossary_files

# Strategy 5.1 template, in order (the test suite compares this with strategy.md).
FIELDS = (
    "Kind", "Domain", "Definition", "Spec", "Report", "Code home", "Evidence", "Status",
    "Open", "Aliases", "Not to be confused with", "Verified", "Related",
)
# Strategy 5.4 homonym terms (the test suite compares this with strategy.md).
HOMONYMS = (
    "OMSI", "Route", "Trip", "Event", "Plugin", "Agent", "Chrono", "Depot",
    "Spline", "Profile", "Path", "Lane",
)
ROW = re.compile(r"^\|\s*\*\*(.+?)\*\*\s*\|\s*(.*?)\s*\|\s*$")
BULLET_NCTBC = re.compile(r"-\s*\*\*Not to be confused with\.?\*\*\s*\S")
TICKED = re.compile(r"`([^`]+)`")
LINK = re.compile(r"\]\(([^)\s]+)\)")
DATE = re.compile(r"(\d{4}-\d{2}-\d{2})")


def table_fields(body):
    """Map field name to value for each `| **Name** | value |` row of an entry."""
    out = {}
    for line in body:
        m = ROW.match(line)
        if m:
            out.setdefault(m.group(1).strip(), m.group(2))
    return out


def homonym_of(title):
    """The strategy 5.4 term an entry heading names: "Event (Bevy)" names Event, "Route" names Route."""
    head = re.sub(r"\s*\(.*$", "", title).strip().strip("`").lower()
    return next((t for t in HOMONYMS if t.lower() == head), None)


def has_not_confused(fields, body):
    """True when the entry has a "Not to be confused with" field with a value, or the bullet form."""
    if "Not to be confused with" in fields:
        return fields["Not to be confused with"].strip("` ") not in ("", "-")
    return any(BULLET_NCTBC.match(line) for line in body)


def code_home_paths(root, value):
    """Repository paths named in backticks in a Code home value.

    A token counts when its first word starts at a top-level name of the repository. A `:line` suffix
    is dropped, a command's flags are dropped (`script.py --flag`), and a pattern or placeholder
    (`*`, `<`, `{`) is not a path and is skipped.
    """
    top = set(os.listdir(root))
    out = []
    for tok in TICKED.findall(value):
        words = tok.split()
        if not words or re.search(r"[*<>{]", words[0]):
            continue
        path = re.sub(r":\d+(?:-\d+)?$", "", words[0])
        if path.split("/")[0] in top:
            out.append(path)
    return out


def spec_target(f, value):
    """(absolute target, fragment) of the first link in a Spec value, or None."""
    m = LINK.search(value)
    if not m:
        return None
    path, _, frag = m.group(1).partition("#")
    target = os.path.normpath(os.path.join(os.path.dirname(f), path)) if path else f
    return target, frag


def spec_findings(root, f, where, value):
    hit = spec_target(f, value)
    if not hit or not hit[1]:
        return []
    target, frag = hit
    if not target.endswith(".md") or not os.path.exists(target):
        return []
    if target.startswith(os.path.join(root, HUB) + os.sep) or frag in anchors(target):
        return []
    return [f"spec: {where} Spec anchor #{frag} names no heading in {os.path.relpath(target, root)}"]


def check_entry(root, f, n, title, body):
    """The non-git findings for one glossary entry."""
    fields = table_fields(body)
    where = f"{os.path.relpath(f, root)}:{n}: entry '{title}'"
    out = []
    if not fields:
        out.append(f"field: {where} has no field table (strategy 5.1)")
    else:
        missing = [k for k in FIELDS if k not in fields]
        if missing:
            out.append(f"field: {where} lacks {', '.join(missing)} (strategy 5.1)")
    term = homonym_of(title)
    if term and not has_not_confused(fields, body):
        out.append(f"homonym: {where} is homonym '{term}' (strategy 5.4) and has no 'Not to be confused with' line")
    for p in code_home_paths(root, fields.get("Code home", "")):
        if not os.path.exists(os.path.join(root, p)):
            out.append(f"code-home: {where} Code home path `{p}` does not exist")
    return out + spec_findings(root, f, where, fields.get("Spec", ""))


def check_entries(root):
    """Field, homonym, Code home and Spec anchor findings for every glossary entry."""
    out = []
    for f in glossary_files(root):
        for title, n, body in glossary_entries(f):
            out += check_entry(root, f, n, title, body)
    return out


def git_date(root, rel, git):
    """YYYY-MM-DD of the last commit that touched rel ('' when none); None when git cannot answer."""
    try:
        r = subprocess.run([git, "log", "-1", "--format=%cI", "--", rel],
                           cwd=root, capture_output=True, text=True, check=False)
    except OSError:
        return None
    if r.returncode != 0:
        return None
    return r.stdout.strip()[:10]


def fresh_paths(root, f, fields):
    """Repository paths a Verified date must not predate: the Spec page and the existing Code home paths."""
    paths = []
    hit = spec_target(f, fields.get("Spec", ""))
    if hit and os.path.exists(hit[0]):
        paths.append(os.path.relpath(hit[0], root))
    code = code_home_paths(root, fields.get("Code home", ""))
    return paths + [p for p in code if os.path.exists(os.path.join(root, p))]


def check_freshness(root, git="git"):
    """Return (findings, note). The note, not a finding, says why the check did not run."""
    findings, cache = [], {}
    for f in glossary_files(root):
        for title, n, body in glossary_entries(f):
            fields = table_fields(body)
            where = f"{os.path.relpath(f, root)}:{n}: entry '{title}'"
            if "Verified" not in fields:
                continue
            m = DATE.match(fields["Verified"].strip())
            if not m:
                findings.append(f"fresh: {where} Verified has no YYYY-MM-DD date")
                continue
            for p in fresh_paths(root, f, fields):
                if p not in cache:
                    cache[p] = git_date(root, p, git)
                if cache[p] is None:
                    return [], "note: freshness skipped, git is not available or the tree is not a git repository"
                if cache[p] > m.group(1):
                    findings.append(f"fresh: {where} Verified {m.group(1)} predates the last commit to {p} "
                                    f"({cache[p]}); re-check (strategy 7.3)")
    return findings, None
