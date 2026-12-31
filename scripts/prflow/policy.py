"""The rules a branch and its pull request must meet at each step. Each check returns a list of
problems; an empty list means it passes. Nothing here writes anything.

The rules come from CLAUDE.md: agents work on `agent/<topic>` branches, merge only into `master`,
and carry no AI attribution in commits or pull request bodies.
"""
from __future__ import annotations

import re

from . import store

BASE = "master"
BRANCH_PREFIX = "agent/"

_ATTRIBUTION = [
    (re.compile(r"^co-authored-by:", re.I | re.M), "a Co-Authored-By trailer"),
    (re.compile(r"generated with", re.I), "a 'Generated with' footer"),
    (re.compile(r"claude[ -](haiku|sonnet|opus|fable)|(haiku|sonnet|opus|fable)[ -]?\d", re.I),
     "a model name"),
    (re.compile(r"claude\.ai/code/session_", re.I), "a session link"),
]


def attribution_problems(text: str) -> list[str]:
    """Attribution lines or model names in a commit message or a pull request body."""
    return [label for pattern, label in _ATTRIBUTION if pattern.search(text)]


def branch_problems(branch: str) -> list[str]:
    if not branch:
        return ["no branch: check one out, or run from a branch worktree"]
    if not branch.startswith(BRANCH_PREFIX):
        return [f"branch {branch!r} must start with {BRANCH_PREFIX!r} (CLAUDE.md section 1)"]
    return []


def base_problems(base: str) -> list[str]:
    if base != BASE:
        return [f"the base must be {BASE!r}, not {base!r} (decision 0009)"]
    return []


def commit_problems(messages: list[str]) -> list[str]:
    problems = []
    for index, message in enumerate(messages):
        found = attribution_problems(message)
        if found:
            subject = message.splitlines()[0] if message else "(empty)"
            problems.append(f"commit {index + 1} ({subject!r}) has {', '.join(found)}")
    return problems


def tree_problems(clean: bool) -> list[str]:
    if not clean:
        return ["tracked files have uncommitted changes; commit or discard them first"]
    return []


def push_problems(local_sha: str, remote_sha: str | None) -> list[str]:
    if remote_sha is None:
        return ["the branch is not on origin yet; push it first: git push -u origin <branch>"]
    if remote_sha != local_sha:
        return [f"origin has {remote_sha[:12]}, the local head is {local_sha[:12]}; push first"]
    return []


def base_ancestry_problems(up_to_date: bool) -> list[str]:
    if not up_to_date:
        return [f"the branch does not contain the tip of origin/{BASE}; merge or rebase it first"]
    return []


def pr_problems(pr: dict, head_sha: str, *, must_be_ready: bool) -> list[str]:
    """Checks on the live pull request: open, the right head, and ready or still a draft."""
    problems = []
    if pr.get("state") != "open":
        problems.append(f"pull request #{pr.get('number')} is {pr.get('state')}, not open")
    pr_head = (pr.get("head") or {}).get("sha")
    if pr_head != head_sha:
        problems.append(
            f"pull request head is {str(pr_head)[:12]}, the local head is {head_sha[:12]}; "
            "push the branch or reopen the pull request"
        )
    is_draft = bool(pr.get("draft"))
    if must_be_ready and is_draft:
        problems.append("the pull request is still a draft; advance it first")
    return problems


def merge_problems(record: dict, head_sha: str, allow_skips: list[str]) -> list[str]:
    """What must hold before a merge: a merge gate that passed on this head, with every skipped
    module named by the caller."""
    gate = store.latest_gate(record, "merge", head_sha)
    if gate is None:
        return ["no merge gate has run on this head; the merge runs it first"]
    if not gate["passed"]:
        return [f"the last merge gate on this head failed ({gate['summary']})"]
    unnamed = [name for name in gate["skipped_modules"] if name not in allow_skips]
    if unnamed:
        return [f"skipped modules must be named with --allow-skip: {', '.join(unnamed)}"]
    return []


def confirm_problems(confirm: str | None, head_sha: str) -> list[str]:
    """A merge needs the head it will merge, typed out: the first 12 characters of the commit."""
    if not confirm:
        return [f"merge needs --confirm {head_sha[:12]} (the commit that will be merged)"]
    if len(confirm) < 7 or not head_sha.startswith(confirm):
        return [f"--confirm {confirm} does not match the head {head_sha[:12]}"]
    return []
