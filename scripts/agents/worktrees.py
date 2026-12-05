#!/usr/bin/env python3
"""List worktrees under worktrees/, and remove the ones whose work is merged.

Usage:
    worktrees.py list
    worktrees.py remove-merged [--base main] [--dry-run]

A worktree is removed only when all of these hold:
  - its checkout has no uncommitted or untracked changes,
  - its branch is merged into the base branch, by ancestry or by a merged pull request found
    with `gh`. Squash merges leave no ancestry, so ancestry alone is not enough.

After removal the branch is deleted, and a REMOVED entry is posted to the forum under the agent
that DEPLOY recorded for the worktree. Rules: docs/agents/CONTRACT.md, section 5.

Standard library only. Needs git; gh is optional.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import shutil
import subprocess
import sys

import forum

WORKTREES_DIR = "worktrees"


def git(cwd: pathlib.Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True)


def worktree_dirs(root: pathlib.Path) -> list:
    base = root / WORKTREES_DIR
    if not base.is_dir():
        return []
    return sorted(p for p in base.iterdir() if p.is_dir())


def branch_of(path: pathlib.Path):
    result = git(path, "rev-parse", "--abbrev-ref", "HEAD")
    return result.stdout.strip() if result.returncode == 0 else None


def is_clean(path: pathlib.Path) -> bool:
    result = git(path, "status", "--porcelain")
    return result.returncode == 0 and result.stdout.strip() == ""


def merged_by_ancestry(root: pathlib.Path, branch: str, base: str) -> bool:
    return git(root, "merge-base", "--is-ancestor", branch, base).returncode == 0


def merged_by_pull_request(root: pathlib.Path, branch: str) -> bool:
    if shutil.which("gh") is None:
        return False
    result = subprocess.run(
        ["gh", "pr", "list", "--head", branch, "--state", "merged", "--json", "number"],
        cwd=root, capture_output=True, text=True,
    )
    return result.returncode == 0 and bool(json.loads(result.stdout or "[]"))


def merge_reason(root: pathlib.Path, branch: str, base: str):
    """Return 'ancestry', 'pull request', or None when the branch is not merged."""
    if merged_by_ancestry(root, branch, base):
        return "ancestry"
    if merged_by_pull_request(root, branch):
        return "pull request"
    return None


def post_removed(root: pathlib.Path, name: str, branch: str, reason: str) -> None:
    agent = forum.find_deploy_agent(root, name)
    if agent is None:
        print(f"warning {name}: no DEPLOY entry in the forum, REMOVED not posted")
        return
    body = f"Removed worktree and deleted branch {branch}; merged by {reason}."
    try:
        forum.post(root, agent, name, "REMOVED", None, body)
    except forum.ForumError as exc:
        print(f"warning {name}: could not post REMOVED: {exc}")


def remove_one(root: pathlib.Path, path: pathlib.Path, base: str, dry_run: bool) -> bool:
    name = path.name
    branch = branch_of(path)
    if branch is None:
        print(f"skip {name}: not a git checkout")
        return False
    if not is_clean(path):
        print(f"skip {name}: uncommitted or untracked changes")
        return False
    reason = merge_reason(root, branch, base)
    if reason is None:
        print(f"keep {name}: branch {branch} is not merged into {base}")
        return False
    if dry_run:
        print(f"would remove {name} ({branch}, merged by {reason})")
        return True
    if git(root, "worktree", "remove", str(path)).returncode != 0:
        print(f"error {name}: git refused to remove the worktree")
        return False
    # Squash-merged branches fail `-d` even though the work is in main, so use `-D`
    # only when the pull request shows the merge.
    delete_flag = "-d" if reason == "ancestry" else "-D"
    if git(root, "branch", delete_flag, branch).returncode != 0:
        print(f"warning {name}: removed the worktree but could not delete branch {branch}")
    print(f"removed {name} ({branch}, merged by {reason})")
    post_removed(root, name, branch, reason)
    return True


def remove_merged(root: pathlib.Path, base: str, dry_run: bool) -> int:
    count = sum(remove_one(root, path, base, dry_run) for path in worktree_dirs(root))
    return count


def list_worktrees(root: pathlib.Path, base: str) -> None:
    for path in worktree_dirs(root):
        branch = branch_of(path)
        clean = branch is not None and is_clean(path)
        reason = merge_reason(root, branch, base) if branch else None
        print(f"{path.name}\t{branch}\tclean={clean}\tmerged={reason or 'no'}")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="List and remove merged worktrees.")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("list", help="show each worktree's branch, state and merge status")
    remove = commands.add_parser("remove-merged", help="remove worktrees whose work is merged")
    remove.add_argument("--base", default="main", help="branch the work must be merged into")
    remove.add_argument("--dry-run", action="store_true", help="report without removing")
    return parser


def main(argv: list | None = None) -> int:
    args = build_parser().parse_args(argv)
    root = forum.repo_root()
    if args.command == "list":
        list_worktrees(root, "main")
        return 0
    count = remove_merged(root, args.base, args.dry_run)
    verb = "would be removed" if args.dry_run else "removed"
    print(f"{count} worktree(s) {verb}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
