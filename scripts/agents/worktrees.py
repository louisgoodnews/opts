#!/usr/bin/env python3
"""List the agent worktrees `../opts-wt-<topic>`, and remove the ones whose work is merged.

Usage:
    worktrees.py list [--base REF]
    worktrees.py remove-merged [--base REF] [--dry-run]

REF is `origin/master` when it exists, else `master`: merges are pushed (decision 0074), and the local
`master` of the main checkout can be behind. Run `git fetch origin` first.

A worktree is removed only when all of these hold:
  - it is on its own branch `agent/<topic>` and has no uncommitted or untracked changes, and no ignored
    files other than build output (`target/`, `__pycache__/`): removal would delete those too,
  - its branch is an ancestor of the base branch: agent branches are merged into `master` without a
    pull request or a squash (decision 0074), so ancestry is enough to see the merge,
  - the forum has a DONE entry for this deployment of the topic: newer than the latest DEPLOY and
    REMOVED of the topic, and newer than the worktree itself. A new branch without commits is an ancestor
    of the base too, so without the entry the agent may not have started. When the order is unclear, the
    worktree stays.

After removal the branch is deleted, and a REMOVED entry is posted to the forum under the agent
that DEPLOY recorded for the worktree. Worktrees are created with scripts/agent-worktree.sh.
Rules: docs/agents/CONTRACT.md, section 5.

Standard library only. Needs git.
"""

from __future__ import annotations

import argparse
import datetime
import pathlib
import subprocess
import sys

import forum

PREFIX = "opts-wt-"
BASES = ("origin/master", "master")
BUILD_OUTPUT = ("target", "__pycache__")  # ignored folders that may be deleted with a worktree


def git(cwd: pathlib.Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True)


def default_base(root: pathlib.Path) -> str:
    """The first of BASES that exists."""
    return next((ref for ref in BASES if git(root, "rev-parse", "-q", "--verify", ref).returncode == 0), BASES[-1])


def topic_of(path: pathlib.Path) -> str:
    """The topic of a worktree `opts-wt-<topic>`: its name in the forum and in its branch."""
    return path.name[len(PREFIX):]


def worktree_dirs(root: pathlib.Path) -> list:
    """The registered worktrees that follow the naming rule and exist on disk."""
    lines = git(root, "worktree", "list", "--porcelain").stdout.splitlines()
    paths = [pathlib.Path(line[len("worktree "):]) for line in lines if line.startswith("worktree ")]
    return sorted(p for p in paths if p.name.startswith(PREFIX) and p.is_dir())


def branch_of(path: pathlib.Path) -> str | None:
    """The checked-out branch, or None for a detached HEAD."""
    result = git(path, "symbolic-ref", "--short", "-q", "HEAD")
    return result.stdout.strip() or None


def is_build_output(ignored: str) -> bool:
    """True for an ignored folder (git ends its path with a slash) with a name in BUILD_OUTPUT."""
    return ignored.endswith("/") and pathlib.PurePosixPath(ignored).name in BUILD_OUTPUT


def files_at_risk(path: pathlib.Path) -> str | None:
    """What a removal would delete besides committed work and build output, or None.
    The options override a user's `status.showUntrackedFiles=no`, which hides untracked files."""
    result = git(path, "status", "--porcelain", "-z", "--untracked-files=all", "--ignored=matching")
    if result.returncode != 0:
        return "git status failed"
    records = [record for record in result.stdout.split("\0") if record]
    if any(not record.startswith("!! ") for record in records):
        return "uncommitted or untracked changes"
    ignored = [record[3:] for record in records if not is_build_output(record[3:])]
    if ignored:
        return f"ignored files that are not build output: {', '.join(ignored)}"
    return None


def is_merged(root: pathlib.Path, branch: str, base: str) -> bool:
    return git(root, "merge-base", "--is-ancestor", branch, base).returncode == 0


def topic_events(text: str, topic: str) -> list:
    """`(type, stamp)` of the topic's DEPLOY, DONE and REMOVED entries, in forum order."""
    events = []
    for header, body in forum.entries(text):
        stamp, _, worktree, kind, _ = header.groups()
        if kind == "DEPLOY":
            worktree = forum.deployment_fields(body).get("worktree")
        if worktree == topic and kind in ("DEPLOY", "DONE", "REMOVED"):
            events.append((kind, stamp))
    return events


def parse_stamp(stamp: str) -> datetime.datetime | None:
    """The time of an entry, or None when it is malformed or has no UTC offset."""
    try:
        time = datetime.datetime.fromisoformat(stamp)
    except ValueError:
        return None
    return time if time.tzinfo else None


def malformed_after(text: str, topic: str) -> bool:
    """True when a header that cannot be read follows the topic's last DONE: it may be a new DEPLOY."""
    unread = False
    for line in text.splitlines():
        if line.startswith("## "):
            header = forum.HEADER.fullmatch(line)
            is_done = header is not None and header.group(3, 4) == (topic, "DONE")
            unread = not is_done and (unread or header is None)
    return unread


def done_problem(root: pathlib.Path, path: pathlib.Path) -> str | None:
    """Why the forum does not show that this deployment of the topic is delivered, or None when it does."""
    text = forum.read_forum(root)
    events = topic_events(text, topic_of(path))
    if not any(kind == "DONE" for kind, _ in events):
        return "the forum has no DONE entry"
    if events[-1][0] != "DONE":
        return f"the forum has a {events[-1][0]} entry after the last DONE"
    times = [parse_stamp(stamp) for _, stamp in events]
    if None in times or malformed_after(text, topic_of(path)):
        return "the order of the forum entries is unclear (run forum.py lint)"
    if any(time >= times[-1] for (kind, _), time in zip(events, times) if kind != "DONE"):
        return "the DONE entry is not newer than the last DEPLOY or REMOVED"
    # git writes the file `.git` of a worktree when it creates the worktree.
    if (path / ".git").stat().st_mtime >= times[-1].timestamp():
        return "the worktree is newer than the DONE entry"
    return None


def keep_reason(root: pathlib.Path, path: pathlib.Path, base: str) -> str | None:
    """Why the worktree must stay, or None when it may be removed."""
    topic, branch = topic_of(path), branch_of(path)
    if branch != f"agent/{topic}":
        return f"on {branch or 'a detached HEAD'}, not on agent/{topic}"
    at_risk = files_at_risk(path)
    if at_risk is not None:
        return at_risk
    if not is_merged(root, branch, base):
        return f"not merged into {base}"
    problem = done_problem(root, path)
    return None if problem is None else f"in {base}, but {problem}"


def post_removed(root: pathlib.Path, topic: str, branch: str, base: str) -> None:
    agent = forum.find_deploy_agent(root, topic)
    if agent is None:
        print(f"warning {topic}: no DEPLOY entry in the forum, REMOVED not posted")
        return
    try:
        forum.post(root, agent, topic, "REMOVED", None,
                   f"Removed worktree and deleted branch {branch}; merged into {base}.")
    except forum.ForumError as exc:
        print(f"warning {topic}: could not post REMOVED: {exc}")


def remove_one(root: pathlib.Path, path: pathlib.Path, base: str, dry_run: bool) -> bool:
    topic, reason = topic_of(path), keep_reason(root, path, base)
    if reason is not None:
        print(f"keep {topic}: {reason}")
        return False
    branch = f"agent/{topic}"
    if dry_run:
        print(f"would remove {topic} ({branch})")
        return True
    if git(root, "worktree", "remove", str(path)).returncode != 0:
        print(f"error {topic}: git refused to remove the worktree")
        return False
    # `-d` also refuses a branch that the main checkout does not contain yet. Then the branch stays.
    if git(root, "branch", "-d", branch).returncode != 0:
        print(f"warning {topic}: removed the worktree, but git kept branch {branch}")
    print(f"removed {topic} ({branch})")
    post_removed(root, topic, branch, base)
    return True


def remove_merged(root: pathlib.Path, base: str, dry_run: bool) -> int:
    return sum(remove_one(root, path, base, dry_run) for path in worktree_dirs(root))


def list_worktrees(root: pathlib.Path, base: str) -> None:
    for path in worktree_dirs(root):
        print(f"{topic_of(path)}\t{branch_of(path) or 'detached'}\t{keep_reason(root, path, base) or 'removable'}")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="List and remove merged agent worktrees.")
    commands = parser.add_subparsers(dest="command", required=True)
    show = commands.add_parser("list", help="show each worktree's topic, branch and why it stays")
    remove = commands.add_parser("remove-merged", help="remove worktrees whose work is merged")
    for command in (show, remove):
        command.add_argument("--base", help="ref the work must be merged into")
    remove.add_argument("--dry-run", action="store_true", help="report without removing")
    return parser


def main(argv: list | None = None) -> int:
    args = build_parser().parse_args(argv)
    root = forum.repo_root()
    base = args.base or default_base(root)
    if args.command == "list":
        list_worktrees(root, base)
        return 0
    count = remove_merged(root, base, args.dry_run)
    print(f"{count} worktree(s) {'would be removed' if args.dry_run else 'removed'}.")
    if count and not args.dry_run:
        print("Now run in each remaining worktree: find crates -name '*.rs' -exec touch {} +  (CLAUDE.md section 4)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
