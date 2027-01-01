#!/usr/bin/env python3
"""OPTS build queue (OPTS-334, CLAUDE.md sections 2 and 4): records code changes, counts them, starts the
batch run at 250 entries, and assigns the errors of a failing batch to the entries.

  add [REV] [--force]   write an entry for commit REV (default HEAD) when it changes code
  count                 entries in docs/queue/entries/ that no batch record lists yet
  due                   exit 0 when count >= THRESHOLD (250), else exit 1
  batch                 print the batch plan and the commands; runs no cargo itself
  seal [NAME]           write docs/queue/batches/NAME.md listing the open entries (after a passing batch)
  explain FILE          assign the errors of a cargo output file to the entries that touched them

Stdlib only (Python 3.11 or newer for tomllib). Format and rule: docs/queue/README.md.
Exit: 0 done, 1 `due` not reached, 2 wrong use or git failure.
"""
import argparse
import re
import subprocess
import sys
import tomllib
from datetime import datetime, timezone
from pathlib import Path

THRESHOLD = 250  # owner figure (OPTS-334); change only by owner decision
WORKSPACE_LIMIT = 40  # a crate with this many dependents runs the whole workspace (decision 0090)
ROOT = Path(__file__).resolve().parents[2]
ERROR = re.compile(r"^error(\[\w+\])?: (.*)$")
WARNING = re.compile(r"^warning(\[\w+\])?: ")
LOCATION = re.compile(r"^\s*--> (.+?):\d+:\d+\s*$")
TICKET = re.compile(r"OPTS-\d+")
CRATE_PATH = re.compile(r"^crates/([^/]+)/")
BATCH_ENTRY = re.compile(r"^\s+- (\S+\.md)\s*$")
FILE_ENTRY = re.compile(r"^\s+- (.+)$")
FIELD = re.compile(r"^- (\w[\w-]*): ?(.*)$")


def entries_dir(root: Path) -> Path:
    return root / "docs" / "queue" / "entries"


def batches_dir(root: Path) -> Path:
    return root / "docs" / "queue" / "batches"


def git(root: Path, *args: str) -> str:
    done = subprocess.run(["git", *args], cwd=root, capture_output=True, encoding="utf-8", check=False)
    if done.returncode != 0:
        raise RuntimeError(f"git {' '.join(args)} failed: {done.stderr.strip()}")
    return done.stdout


def is_code(path: str) -> bool:
    """Markdown is no code (CLAUDE.md section 2). A Markdown file that a build or test reads is not
    detected here: `add --force` records such a commit."""
    return not path.endswith(".md")


def crates_of(paths: list[str]) -> list[str]:
    return sorted({m.group(1) for p in paths if (m := CRATE_PATH.match(p))})


def outside_crates(paths: list[str]) -> bool:
    """A Rust or manifest file outside every crate: the batch then runs the whole workspace."""
    return any(not CRATE_PATH.match(p) and (p.endswith((".rs", ".toml", ".lock")) or p.endswith("build.rs"))
               for p in paths)


def add(root: Path, rev: str = "HEAD", force: bool = False, now: datetime | None = None) -> Path | None:
    """Writes the entry of commit `rev`. Returns its path, or None when the commit changes no code."""
    commit = git(root, "rev-parse", "--verify", f"{rev}^{{commit}}").strip()
    short = commit[:8]
    existing = sorted(entries_dir(root).glob(f"*-{short}.md"))
    if existing:
        return existing[0]
    files = git(root, "diff-tree", "--no-commit-id", "--name-only", "-r", "--root", commit).split()
    if not force and not any(is_code(f) for f in files):
        return None
    body = git(root, "log", "-1", "--format=%B", commit)
    subject = body.splitlines()[0] if body else ""
    branch = git(root, "rev-parse", "--abbrev-ref", "HEAD").strip()
    now = now or datetime.now(timezone.utc)
    tickets = sorted(set(TICKET.findall(body)))
    crates = crates_of(files)
    text = [
        f"# Queue entry {now.strftime('%Y%m%dT%H%M%SZ')}-{short}", "",
        f"- commit: {commit}", f"- short: {short}", f"- branch: {branch}",
        f"- recorded: {now.strftime('%Y-%m-%dT%H:%M:%SZ')}", f"- subject: {subject}",
        f"- tickets: {', '.join(tickets) or 'none'}", f"- crates: {', '.join(crates) or 'none'}",
        f"- workspace: {'yes' if outside_crates(files) else 'no'}", "- files:",
        *[f"  - {f}" for f in files], "",
    ]
    path = entries_dir(root) / f"{now.strftime('%Y%m%dT%H%M%SZ')}-{short}.md"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(text), encoding="utf-8")
    return path


def parse_entry(text: str) -> dict:
    """Reads one entry file: `- key: value` lines and the `  - path` list under `- files:`."""
    entry: dict = {"files": []}
    in_files = False
    for line in text.splitlines():
        if in_files and (item := FILE_ENTRY.match(line)):
            entry["files"].append(item.group(1).strip())
            continue
        in_files = False
        if field := FIELD.match(line):
            key, value = field.group(1), field.group(2).strip()
            if key == "files":
                in_files = True
            elif key in ("tickets", "crates"):
                entry[key] = [] if value in ("", "none") else [v.strip() for v in value.split(",")]
            else:
                entry[key] = value
    return entry


def load_entries(root: Path) -> dict[str, dict]:
    """Every entry by file name, sorted by name (time order)."""
    folder = entries_dir(root)
    if not folder.is_dir():
        return {}
    return {p.name: parse_entry(p.read_text(encoding="utf-8")) for p in sorted(folder.glob("*.md"))}


def sealed(root: Path) -> set[str]:
    names: set[str] = set()
    for batch in batches_dir(root).glob("*.md") if batches_dir(root).is_dir() else []:
        names |= {m.group(1) for line in batch.read_text(encoding="utf-8").splitlines()
                  if (m := BATCH_ENTRY.match(line))}
    return names


def pending(root: Path) -> list[str]:
    """File names of the entries that no batch record lists."""
    done = sealed(root)
    return [name for name in load_entries(root) if name not in done]


def dependents_map(root: Path) -> dict[str, set[str]]:
    """Package name -> the workspace packages that depend on it, read from crates/*/Cargo.toml (no cargo run)."""
    deps: dict[str, set[str]] = {}
    for manifest in sorted((root / "crates").glob("*/Cargo.toml")) if (root / "crates").is_dir() else []:
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
        name = data.get("package", {}).get("name", manifest.parent.name)
        used = set()
        for table in ("dependencies", "dev-dependencies", "build-dependencies"):
            used |= set(data.get(table, {}))
        deps[name] = used
    reverse: dict[str, set[str]] = {}
    for name, used in deps.items():
        for other in used & set(deps):
            reverse.setdefault(other, set()).add(name)
    return reverse


def closure(start: set[str], reverse: dict[str, set[str]]) -> set[str]:
    """The crates in `start` and every crate that depends on them, directly or not."""
    found, todo = set(start), list(start)
    while todo:
        for dependent in reverse.get(todo.pop(), set()) - found:
            found.add(dependent)
            todo.append(dependent)
    return found


def plan(root: Path) -> str:
    """The batch plan and the commands to run. It names the crates; it runs nothing."""
    open_names = pending(root)
    if not open_names:
        return "queue: no open entries, no batch needed"
    entries = load_entries(root)
    crates = {c for n in open_names for c in entries[n].get("crates", [])}
    workspace = any(entries[n].get("workspace") == "yes" for n in open_names)
    head = f"queue: {len(open_names)} open entries, threshold {THRESHOLD}"
    if not crates and not workspace:
        return "\n".join([head, "no crate or Rust file changed: no cargo batch is needed",
                          "scripts only: python3 scripts/local_ci.py --only 30-script-tests",
                          "on success: python3 scripts/queue/queue.py seal"])
    reverse = dependents_map(root)
    affected = closure(crates, reverse)
    full = workspace or len(affected) - len(crates) >= WORKSPACE_LIMIT
    flags = "--workspace" if full else " ".join(f"-p {c}" for c in sorted(affected))
    return "\n".join([
        head,
        f"crates changed: {', '.join(sorted(crates)) or 'none (workspace files)'}",
        f"crates affected (with dependents): {'whole workspace' if full else ', '.join(sorted(affected))}",
        "commands (run from the repository root, one build at a time):",
        f"  python3 scripts/locked.py cargo check {flags}",
        f"  python3 scripts/locked.py cargo test {flags} --no-fail-fast",
        f"  python3 scripts/locked.py cargo build {flags}",
        "on failure: python3 scripts/queue/queue.py explain <output file>  (entries stay open)",
        "on success: python3 scripts/queue/queue.py seal"])


SUMMARY = ("could not compile", "aborting due to")


def blocks(text: str) -> list[tuple[str, list[str]]]:
    """Error blocks of cargo output: (message, lines of the block). A warning or a summary line ends
    a block; summaries and warnings are not errors and are left out."""
    found: list[tuple[str, list[str]]] = []
    current: tuple[str, list[str]] | None = None
    for line in text.splitlines():
        if (m := ERROR.match(line)):
            current = None if m.group(2).startswith(SUMMARY) else (m.group(2), [line])
            if current:
                found.append(current)
        elif WARNING.match(line):
            current = None
        elif current is not None:
            current[1].append(line)
    return found


def assign(text: str, entries: dict[str, dict]) -> tuple[dict[str, list[str]], list[str]]:
    """Maps each error to the entries that touched its file (preferred) or its crate.
    Returns (entry name -> error lines, error lines that no entry owns)."""
    owned: dict[str, list[str]] = {}
    unowned: list[str] = []
    for message, body in blocks(text):
        location = next((m.group(1) for line in body if (m := LOCATION.match(line))), None)
        label = f"{message} at {location}" if location else message
        if location is None:
            unowned.append(f"{message} (no file path)")
            continue
        crate = CRATE_PATH.match(location)
        by_file = [n for n, e in entries.items() if location in e.get("files", [])]
        by_crate = [n for n, e in entries.items() if crate and crate.group(1) in e.get("crates", [])]
        targets = by_file or by_crate
        if not targets:
            unowned.append(label)
        for name in targets:
            owned.setdefault(name, []).append(label)
    return owned, unowned


def explain(root: Path, text: str) -> str:
    entries = load_entries(root)
    owned, unowned = assign(text, entries)
    out = []
    for name in sorted(owned):
        e = entries[name]
        out.append(f"entry {name} (commit {e.get('short', '?')}, {e.get('branch', '?')}, "
                   f"tickets {', '.join(e.get('tickets', [])) or 'none'}):")
        out += [f"  - {label}" for label in owned[name]]
    out.append(f"errors that belong to no entry: {len(unowned)}")
    out += [f"  - {label}" for label in unowned]
    return "\n".join(out)


def main(argv: list[str] | None = None, root: Path = ROOT) -> int:
    parser = argparse.ArgumentParser(prog="queue", description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    add_p = sub.add_parser("add", help="write the entry of a code commit")
    add_p.add_argument("rev", nargs="?", default="HEAD")
    add_p.add_argument("--force", action="store_true", help="record even if only Markdown changed")
    sub.add_parser("count", help="open entries")
    sub.add_parser("due", help="exit 0 at the threshold")
    sub.add_parser("batch", help="print the batch plan")
    seal_p = sub.add_parser("seal", help="record the open entries as a passed batch")
    seal_p.add_argument("name", nargs="?", default=None)
    explain_p = sub.add_parser("explain", help="assign the errors of a cargo output file")
    explain_p.add_argument("file", type=Path)
    args = parser.parse_args(argv)
    try:
        if args.command == "add":
            path = add(root, args.rev, args.force)
            print(f"entry: {path.relative_to(root)}" if path else "no code change: no entry")
        elif args.command == "count":
            print(len(pending(root)))
        elif args.command == "due":
            due = len(pending(root)) >= THRESHOLD
            print(f"{len(pending(root))} open of {THRESHOLD}: {'batch due' if due else 'not due'}")
            return 0 if due else 1
        elif args.command == "batch":
            print(plan(root))
        elif args.command == "seal":
            names = pending(root)
            name = args.name or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
            if not names:
                print("no open entries to seal")
                return 0
            batches_dir(root).mkdir(parents=True, exist_ok=True)
            lines = [f"# Queue batch {name}", "", f"- sealed: {datetime.now(timezone.utc):%Y-%m-%dT%H:%M:%SZ}",
                     f"- entries: {len(names)}", "- list:", *[f"  - {n}" for n in names], ""]
            (batches_dir(root) / f"{name}.md").write_text("\n".join(lines), encoding="utf-8")
            print(f"sealed {len(names)} entries in docs/queue/batches/{name}.md")
        elif args.command == "explain":
            print(explain(root, args.file.read_text(encoding="utf-8", errors="replace")))
    except RuntimeError as error:
        print(f"queue: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
