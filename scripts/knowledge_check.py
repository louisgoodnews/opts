#!/usr/bin/env python3
"""Checks the knowledge hub (`docs/knowledge/`) and re-runs the census counts it quotes.

Three kinds of finding, one line each:
  link     a relative Markdown link in `docs/knowledge/**/*.md` names a file that does not exist, or a
           `#anchor` that matches no heading (GitHub slug) or `<a id>` in the target file.
  source   a `###` entry in `docs/knowledge/glossary/*.md` has no evidence tag (strategy section 3.1:
           [C] [S] [H] [K] [M] [R], 📚, 🌐, ❓) or no link / `file:line` citation.
  census   the file count and the extension-key count that `reports/01-installation-inventory.md`
           states are recomputed on an OMSI install, read-only, names and counts only:
             files: `find <install> -type f | wc -l` (regular files, symlinks not followed)
             keys:  distinct lower-case text after the last dot of each file name, with
                    "(no extension)" for names without a dot (report 01, Extension census).
           Skipped with a note, not an error, when no `--install PATH` is given or it is absent.

Exit 0 when clean, 1 with one line per finding. `--check` is the default mode and may be passed
explicitly. Usage: python3 scripts/knowledge_check.py [--check] [--install PATH]
"""
import argparse
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HUB = os.path.join("docs", "knowledge")
CENSUS_REPORT = os.path.join("reports", "01-installation-inventory.md")
EVIDENCE = re.compile(r"\[(?:C|S|H|K|M|R)(?:\]|:)|📚|🌐|❓")
CITATION = re.compile(r"\]\([^)\s]+\)|\w[\w./\\-]*\.\w+:\d+")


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
    text = strip_fences(read(path))
    seen, out = {}, set()
    for m in re.finditer(r"^#{1,6}\s+(.*?)\s*$", text, flags=re.M):
        base = slug(m.group(1))
        n = seen.get(base, 0)
        out.add(base if n == 0 else f"{base}-{n}")
        seen[base] = n + 1
    out.update(re.findall(r'<a\s+(?:name|id)="([^"]+)"', text))
    return out


def check_links(root):
    findings = []
    anchor_cache = {}
    for f in sorted(glob.glob(os.path.join(root, HUB, "**", "*.md"), recursive=True)):
        rel = os.path.relpath(f, root)
        text = strip_fences(read(f))
        for m in re.finditer(r"\]\(([^)\s]+)\)", text):
            url = m.group(1)
            if url.startswith(("http://", "https://", "mailto:")):
                continue
            line = text.count("\n", 0, m.start()) + 1
            path, _, frag = url.partition("#")
            target = f if not path else os.path.normpath(os.path.join(os.path.dirname(f), path))
            if not os.path.exists(target):
                findings.append(f"link: {rel}:{line}: broken link {url} (no such file)")
                continue
            if frag and target.endswith(".md"):
                if target not in anchor_cache:
                    anchor_cache[target] = anchors(target)
                if frag not in anchor_cache[target]:
                    findings.append(
                        f"anchor: {rel}:{line}: {url} names no heading in "
                        f"{os.path.relpath(target, root)}"
                    )
    return findings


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


def check_glossary(root):
    findings = []
    for f in sorted(glob.glob(os.path.join(root, HUB, "glossary", "*.md"))):
        rel = os.path.relpath(f, root)
        for title, n, body in glossary_entries(f):
            text = "\n".join(body)
            if not EVIDENCE.search(text):
                findings.append(f"source: {rel}:{n}: entry '{title}' has no evidence tag (strategy 3.1)")
            if not CITATION.search(text):
                findings.append(f"source: {rel}:{n}: entry '{title}' has no link or file:line citation")
    return findings


def census(install):
    """Return (regular files, distinct extension keys, unreadable directories) under install."""
    files, keys, unreadable = 0, set(), []
    stack = [install]
    while stack:
        d = stack.pop()
        try:
            entries = list(os.scandir(d))
        except OSError:
            unreadable.append(d)
            continue
        for e in entries:
            if e.is_dir(follow_symlinks=False):
                stack.append(e.path)
            elif e.is_file(follow_symlinks=False):
                files += 1
                i = e.name.rfind(".")
                keys.add(e.name[i + 1:].lower() if i >= 0 else "(no extension)")
    return files, len(keys), unreadable


def report_counts(root):
    """The file total and key count that report 01 states, or None where it no longer states them."""
    text = read(os.path.join(root, HUB, CENSUS_REPORT))
    files = re.search(r"Totals: \*\*([\d,]+) files", text)
    keys = re.search(r"Result: \*\*(\d+) keys\*\*", text)
    if not files or not keys:
        return None
    return int(files.group(1).replace(",", "")), int(keys.group(1))


def check_census(root, install):
    """Return (findings, note). The note explains a skip and is not a finding."""
    if install is None:
        return [], "note: census skipped, no --install PATH given"
    if not os.path.isdir(install):
        return [], f"note: census skipped, no install directory at {install}"
    stated = report_counts(root)
    if stated is None:
        return [f"census: {CENSUS_REPORT} no longer states the file and key counts"], None
    files, keys, unreadable = census(install)
    findings = [f"census: cannot read directory {d}" for d in unreadable]
    if files != stated[0]:
        findings.append(f"census: files on install {files}, report 01 states {stated[0]}")
    if keys != stated[1]:
        findings.append(f"census: extension keys on install {keys}, report 01 states {stated[1]}")
    return findings, None


def main(argv=None, root=ROOT):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true", help="exit 1 on findings (the default mode)")
    ap.add_argument("--install", metavar="PATH", help="OMSI 2 install to re-run the census on (read-only)")
    args = ap.parse_args(argv)

    link = check_links(root)
    source = check_glossary(root)
    cen, note = check_census(root, args.install)
    if note:
        print(note)
    findings = link + source + cen
    for f in findings:
        print(f)
    kinds = {
        "link": sum(f.startswith("link:") for f in findings),
        "anchor": sum(f.startswith("anchor:") for f in findings),
        "source": sum(f.startswith("source:") for f in findings),
        "census": sum(f.startswith("census:") for f in findings),
    }
    print(f"{len(findings)} finding(s): " + ", ".join(f"{k} {v}" for k, v in kinds.items()))
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
