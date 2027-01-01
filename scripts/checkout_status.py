#!/usr/bin/env python3
"""Reports which checkouts of this repository are behind `origin/master`: the main checkout and every worktree
listed by `git worktree list --porcelain`. Read only: no checkout is changed (OPTS-248).

    python3 scripts/checkout_status.py           # every checkout
    python3 scripts/checkout_status.py --fetch   # fetch origin/master first (updates the ref, no checkout)
    python3 scripts/checkout_status.py --main    # the main checkout only; exit 1 when it is behind

Counts compare the local ref refs/remotes/origin/master with each HEAD. Run it from any checkout of the repo.
Exit codes: 0 ok, 1 (--main only) the main checkout is behind, 2 git failed or the main checkout is missing."""
from __future__ import annotations

import argparse
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path
from typing import Optional

REF = "refs/remotes/origin/master"
MAIN_BRANCH = "master"
WORKERS = 8  # git is the cost; a small pool keeps 70 worktrees to a few seconds


class GitError(RuntimeError):
    """A git command that failed; the message is shown in the report."""


@dataclass
class Checkout:
    """One checkout and its position against origin/master."""

    path: Path
    is_main: bool
    branch: Optional[str] = None  # None when HEAD is detached
    head: str = ""
    state: str = "ok"  # ok, missing (folder gone) or error (git failed)
    behind: int = 0
    ahead: int = 0
    dirty: bool = False
    note: str = ""

    @property
    def merged(self) -> bool:
        """A removal candidate: a clean worktree whose HEAD is contained in origin/master."""
        return self.state == "ok" and not self.is_main and not self.dirty and self.ahead == 0


def git(cwd: Path, *args: str) -> str:
    """Run git in `cwd` and return its stdout; a failing command raises GitError with git's own message."""
    done = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True,
                          encoding="utf-8", errors="replace", check=False)
    if done.returncode != 0:
        raise GitError(done.stderr.strip() or f"git {args[0]} failed with exit {done.returncode}")
    return done.stdout


def parse_worktrees(text: str) -> list[dict[str, str]]:
    """Split `git worktree list --porcelain` into one dict per worktree. Flag lines (`detached`, `prunable`) map to ''."""
    records: list[dict[str, str]] = []
    current: dict[str, str] = {}
    for line in text.splitlines() + [""]:
        if not line:
            if current:
                records.append(current)
            current = {}
            continue
        key, _, value = line.partition(" ")
        current[key] = value
    return records


def read_checkouts(root: Path) -> list[Checkout]:
    """One Checkout per worktree; git lists the main checkout first. Bare entries are skipped."""
    checkouts: list[Checkout] = []
    for rec in parse_worktrees(git(root, "worktree", "list", "--porcelain")):
        if "bare" in rec:
            continue
        branch = rec.get("branch", "").replace("refs/heads/", "", 1) or None
        state = "missing" if "prunable" in rec else "ok"
        checkouts.append(Checkout(path=Path(rec["worktree"]), is_main=not checkouts, branch=branch,
                                  head=rec.get("HEAD", "")[:7], state=state))
    return checkouts


def inspect(co: Checkout) -> Checkout:
    """Fill in behind, ahead and dirty for one checkout. Only git calls in here, so the pool runs them in parallel."""
    if co.state == "missing" or not co.path.is_dir():
        co.state = "missing"
        co.note = "folder missing (git worktree prune removes it)"
        return co
    try:
        behind, ahead = git(co.path, "rev-list", "--left-right", "--count", f"{REF}...HEAD").split()
        co.behind, co.ahead = int(behind), int(ahead)
        co.dirty = bool(git(co.path, "status", "--porcelain").strip())
    except (GitError, ValueError) as exc:
        co.state = "error"
        co.note = ((str(exc).strip().splitlines() or ["git failed"])[0])
    return co


def gather(root: Path, fetch: bool) -> list[Checkout]:
    """Every checkout of the repository at `root`, inspected in a small thread pool. Raises GitError."""
    if fetch:
        git(root, "fetch", "--quiet", "origin", f"+refs/heads/{MAIN_BRANCH}:{REF}")
    if subprocess.run(["git", "rev-parse", "--verify", "--quiet", REF], cwd=root, capture_output=True).returncode:
        raise GitError(f"{REF} does not exist; run again with --fetch")
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        return list(pool.map(inspect, read_checkouts(root)))


def describe(co: Checkout) -> str:
    """The status column: flags in words, `clean` when none apply."""
    flags = []
    if co.is_main:
        flags.append("main")
    if co.dirty:
        flags.append("changed files")
    if co.merged:
        flags.append("merged into origin/master: removal candidate")
    if co.state != "ok":
        flags.append(co.note)
    return ", ".join(flags) or "clean"


def table(checkouts: list[Checkout]) -> str:
    """Aligned text table; behind and ahead show `-` when the checkout could not be read."""
    rows = [("CHECKOUT", "BRANCH", "BEHIND", "AHEAD", "STATUS")]
    for co in checkouts:
        counts = (str(co.behind), str(co.ahead)) if co.state == "ok" else ("-", "-")
        rows.append((str(co.path), co.branch or f"(detached {co.head})", *counts, describe(co)))
    widths = [max(len(row[i]) for row in rows) for i in range(4)]
    return "\n".join("  ".join(cell.ljust(w) for cell, w in zip(row, widths)) + "  " + row[4] for row in rows)


def advice(co: Checkout) -> Optional[str]:
    """The exact command for the owner: only for the main checkout, when it is behind and clean on master."""
    if not co.is_main or co.state != "ok" or co.behind == 0:
        return None
    if co.dirty:
        return f"{co.path}: behind by {co.behind}, but has changed files; no command given until they are resolved."
    if co.branch != MAIN_BRANCH:
        return f"{co.path}: behind by {co.behind}, but not on {MAIN_BRANCH} ({co.branch or 'detached'}); no command given."
    if co.ahead:
        return f"{co.path}: diverged (ahead {co.ahead}, behind {co.behind}); --ff-only cannot apply, the owner decides."
    quoted = f'"{co.path}"' if " " in str(co.path) else str(co.path)
    return f"{co.path}: behind by {co.behind}. To catch up, run:\n  git -C {quoted} merge --ff-only origin/master"


def totals(checkouts: list[Checkout]) -> str:
    """One summary line for the full report."""
    return (f"{len(checkouts)} checkouts: {sum(1 for c in checkouts if c.behind)} behind origin/master, "
            f"{sum(1 for c in checkouts if c.dirty)} with changed files, "
            f"{sum(1 for c in checkouts if c.merged)} merged (removal candidates), "
            f"{sum(1 for c in checkouts if c.state != 'ok')} missing or in error.")


def main(argv: Optional[list[str]] = None) -> int:
    parser = argparse.ArgumentParser(description="Report checkouts that fall behind origin/master (read only).")
    parser.add_argument("--fetch", action="store_true", help="fetch origin/master first (updates the ref only)")
    parser.add_argument("--main", action="store_true", help="report only the main checkout; exit 1 when behind")
    args = parser.parse_args(argv)
    try:
        checkouts = gather(Path.cwd(), args.fetch)
    except GitError as exc:
        print(f"checkout_status: {exc}", file=sys.stderr)
        return 2
    shown = checkouts[:1] if args.main else checkouts
    print(table(shown))
    for co in shown:
        line = advice(co)
        if line:
            print(line)
    if args.main:
        return 2 if checkouts[0].state != "ok" else int(checkouts[0].behind > 0)
    print(totals(checkouts))
    return 0


if __name__ == "__main__":
    sys.exit(main())
