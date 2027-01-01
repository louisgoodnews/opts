#!/usr/bin/env python3
"""One-off migration of the issue files to the template's planning layout (decision 0093).

    migrate_issues.py move                    git mv docs/dev/issues/OPTS-*.md into docs/planning/issues/<type>/
    migrate_issues.py frontmatter [REF]       prepend YAML frontmatter to every issue file that has none
    migrate_issues.py report                  list the values that were not read from an explicit row

Everything is derived from the file's own heading and `| Field | Value |` table, and from git; the
heading, the table and the body stay as they are. `created` and `updated` are the dates of the first and
the last commit of the file up to REF (default HEAD). It stays in the repository for issue files that
arrive from branches older than the move. Links inside a moved file are not rewritten; check_links.py
reports them.

Standard library only.
"""

from __future__ import annotations

import datetime
import json
import pathlib
import re
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import planning  # noqa: E402
from commit_hash import HEX_TOKEN, resolved_commits  # noqa: E402

HEADING = re.compile(r"^# (OPTS-\d{3,}): (.+?)\s*$", re.MULTILINE)
PRIORITY_WORDS = {"P0": "critical", "P1": "high", "P2": "medium", "P3": "low"}
SEVERITY_WORDS = {"blocker": "critical", "major": "major", "minor": "minor"}
PRIORITY_OF_SEVERITY = {"critical": "critical", "major": "high", "minor": "low"}
# `open`, `in progress` and so on, to the frontmatter status. `decided` is judged in `status_of`.
STATUS_WORDS = {"open": "backlog", "in progress": "in-progress", "in review": "in-progress",
                "partly done": "in-progress", "blocked": "blocked", "done": "done",
                "deferred": "backlog", "superseded": "dropped"}

BUG_SEVERITY = re.compile(r"\((?:safety|robustness|correctness|player)\b")
# Titles that say something is missing, not measured or not decided.
GAP_TITLE = re.compile(
    r"\buntested\b|\bgaps\b|\bcites? no commit\b|\bno (?:fuzz|owner decision|scope note|plan|decision|credits|total-line)\b"
    r"|\bnot (?:read|evidenced|checked|done|measured|planned|yet trustworthy)\b", re.IGNORECASE)
# Titles that say the program (or a record) does something wrong.
BUG_TITLE = re.compile(
    r"\b(?:does not|do not) (?:scroll|respond|register|need)|\bbroken\b|\bwrongly\b|\btoo strong\b|\binvisible\b"
    r"|\btransparent\b|\bcreeps\b|\bdisappears\b|\bbrightens\b|\breads as rain\b|\bnot smoke\b|\bnot on their own track\b"
    r"|\bignores\b|\bout of line\b|\bfell back\b|\bwithout a catalogue\b|\bas \"blend\"|\bsays 0 skipped\b"
    r"|\bstill says\b|\bfalls behind\b|\bload-sensitive\b", re.IGNORECASE)


def heading_of(text: str) -> tuple:
    match = HEADING.search(text)
    if not match:
        raise ValueError("no '# OPTS-NNN: title' heading")
    return match.group(1), match.group(2)


def type_of(title: str, rows: dict) -> tuple:
    """`(type, reason)` from the Kind, Epic, Parent and Severity rows, then from the title; else a task."""
    severity = rows.get("Severity", "")
    if title.startswith("Epic:") or rows.get("Kind", "").startswith("epic"):
        return "epic", "title or Kind row"
    if rows.get("Kind", "").startswith("research"):
        return "task", "Kind row"
    if title.startswith("Feature:") or severity.startswith("feature"):
        return "story", "title or Severity row"
    if "Epic" in rows or "Parent" in rows:
        return "story", "Epic or Parent row"
    if GAP_TITLE.search(title):
        return "gap", "guess: title wording"
    if BUG_SEVERITY.search(severity):
        return "bug", "Severity row"
    if BUG_TITLE.search(title):
        return "bug", "guess: title wording"
    return "task", "guess: nothing says otherwise"


def severity_of(rows: dict) -> str | None:
    words = re.findall(r"[a-z]+", rows.get("Severity", "").lower())
    return SEVERITY_WORDS.get(words[0]) if words else None


def priority_of(rows: dict) -> tuple:
    """`(priority, reason)`: the Priority row, else the Severity row, else medium."""
    word = rows.get("Priority", "").split(" ")[0]
    if word in PRIORITY_WORDS:
        return PRIORITY_WORDS[word], "Priority row"
    severity = severity_of(rows)
    if severity:
        return PRIORITY_OF_SEVERITY[severity], "guess: from Severity"
    return "medium", "guess: default"


def status_of(rows: dict) -> tuple:
    """`(status, reason)`. A `decided` row that still names open work (`Open:`) is backlog, else done."""
    row = rows.get("Status", "")
    word = planning.status_word(row)
    if word is None:
        raise ValueError(f"unknown Status {row[:40]!r}")
    if word == "decided":
        return ("backlog" if re.search(r"\bOpen:", row) else "done"), "guess: decided"
    reason = f"guess: {word}" if word == "in review" else "Status row"
    return STATUS_WORDS[word], reason


def resolution_of(status: str, rows: dict) -> str | None:
    if status not in planning.TERMINAL:
        return None
    row = rows["Status"]
    if re.search(r"\bas won't do\b", row):
        return "wont-do"
    if status == "dropped" or re.search(r"\bas obsolete\b", row):
        return "obsolete"
    return "completed"


def milestone_of(rows: dict) -> str | None:
    """The milestone the row starts with; `none; moved from M-0159` and the like are null."""
    match = re.match(r"\[?(M-\d{4})\b", rows.get("Milestone", ""))
    return match.group(1) if match else None


def ids_in(text: str) -> list:
    return list(dict.fromkeys(planning.ISSUE_ID.findall(text)))


def blockers_of(rows: dict) -> list:
    text = f"{rows.get('Status', '')} . {rows.get('Depends on', '')}"
    found = re.findall(r"(?:blocked by|depends on) ((?:\[?OPTS-\d{3,}\]?(?:\([^)]*\))?(?:, | and )?)+)", text)
    return ids_in(" ".join(found))


def epic_of(rows: dict) -> str | None:
    return next(iter(ids_in(rows.get("Epic", "") + rows.get("Parent", ""))), None)


def frontmatter(text: str, known: set, commits: set, dates: tuple) -> str:
    """The frontmatter block of one issue. `known` are the IDs with a file, `commits` the hashes that
    git resolves, `dates` the first and last commit date."""
    issue, title = heading_of(text)
    rows = planning.table_rows(text)
    status = status_of(rows)[0]
    blocked, epic = blockers_of(rows), epic_of(rows)
    related = [i for i in ids_in(" ".join(v for k, v in rows.items() if k != "Issue"))
               if i in known and i not in blocked + [issue, epic]]
    hashes = [h for h in dict.fromkeys(HEX_TOKEN.findall(rows["Status"])) if h in commits]
    labels = ["deferred"] if planning.status_word(rows["Status"]) == "deferred" else []
    fields = [("id", issue), ("type", type_of(title, rows)[0]), ("title", json.dumps(title, ensure_ascii=False)),
              ("status", status), ("resolution", resolution_of(status, rows)), ("priority", priority_of(rows)[0]),
              ("severity", severity_of(rows)), ("milestone", milestone_of(rows)), ("epic", epic),
              ("blocked_by", blocked), ("relates_to", related), ("commits", hashes), ("labels", labels),
              ("created", dates[0]), ("updated", dates[1])]
    return "---\n" + "".join(f"{key}: {scalar(value)}\n" for key, value in fields) + "---\n\n"


def scalar(value) -> str:
    if value is None:
        return "null"
    return f"[{', '.join(value)}]" if isinstance(value, list) else value


def git_dates(root: pathlib.Path, ref: str) -> dict:
    """{file name: (first date, last date)} of the commits up to `ref` that touched an issue file."""
    log = subprocess.run(["git", "log", "--format=@%as", "--name-only", ref, "--",
                          str(planning.OLD_ISSUES), str(planning.ISSUES)],
                         cwd=root, capture_output=True, text=True, check=True).stdout
    dates: dict = {}
    day = ""
    for line in log.splitlines():
        if line.startswith("@"):
            day = line[1:]
        elif line:
            first, last = dates.get(line.rsplit("/", 1)[-1], (day, day))
            dates[line.rsplit("/", 1)[-1]] = (min(first, day), max(last, day))
    return dates


def issue_files(root: pathlib.Path) -> list:
    return sorted((root / planning.ISSUES).rglob("OPTS-*.md"))


def move(root: pathlib.Path) -> int:
    count = 0
    for path in sorted((root / planning.OLD_ISSUES).glob("OPTS-*.md")):
        text = path.read_text(encoding="utf-8")
        kind = type_of(heading_of(text)[1], planning.table_rows(text))[0]
        folder = root / planning.ISSUES / planning.FOLDERS[kind]
        folder.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "mv", str(path), str(folder / path.name)], cwd=root, check=True)
        count += 1
    print(f"moved {count} issue files")
    return 0


def add_frontmatter(root: pathlib.Path, ref: str) -> int:
    texts = {p: p.read_text(encoding="utf-8") for p in issue_files(root)}
    known = {heading_of(t)[0] for t in texts.values()}
    todo = {p: t for p, t in texts.items() if not planning.FRONTMATTER.match(t)}
    tokens = sorted({h for t in todo.values() for h in HEX_TOKEN.findall(planning.table_rows(t).get("Status", ""))})
    commits, dates = resolved_commits(tokens, root), git_dates(root, ref)
    today = datetime.date.today().isoformat()
    for path, text in todo.items():
        block = frontmatter(text, known, commits, dates.get(path.name, (today, today)))
        path.write_text(block + text, encoding="utf-8", newline="\n")
    print(f"wrote frontmatter to {len(todo)} issue files")
    return 0


def report(root: pathlib.Path) -> int:
    for path in issue_files(root):
        text = path.read_text(encoding="utf-8")
        issue, title = heading_of(text)
        rows = planning.table_rows(text)
        for name, (value, reason) in (("type", type_of(title, rows)), ("priority", priority_of(rows)),
                                      ("status", status_of(rows))):
            if reason.startswith("guess"):
                print(f"{issue}\t{name}\t{value}\t{reason}\t{title}")
    return 0


def main(argv: list) -> int:
    command = argv[1] if len(argv) > 1 else ""
    if command == "move":
        return move(planning.ROOT)
    if command == "frontmatter":
        return add_frontmatter(planning.ROOT, argv[2] if len(argv) > 2 else "HEAD")
    if command == "report":
        return report(planning.ROOT)
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
