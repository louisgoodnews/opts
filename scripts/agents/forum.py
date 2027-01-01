#!/usr/bin/env python3
"""Post to and check the agent forum, docs/agents/FORUM.md.

Usage:
    forum.py post --agent AGT-007 --worktree parse-links --type STATUS \
                  [--item OPTS-251] [--message TEXT]
    forum.py lint

`post` reads the entry body from stdin when --message is omitted. The forum lives in the main
checkout, so the script finds it from any worktree. Rules: docs/agents/CONTRACT.md, section 7.

Standard library only.
"""

from __future__ import annotations

import argparse
import datetime
import pathlib
import re
import subprocess
import sys

FORUM_RELPATH = pathlib.PurePosixPath("docs/agents/FORUM.md")
TEMPLATE_RELPATH = pathlib.PurePosixPath("docs/agents/FORUM.template.md")
COORDINATOR = "COORD"
COORDINATOR_WORKTREE = "main"  # the main checkout, not a branch
COORDINATOR_TYPES = frozenset({"DEPLOY", "DECISION", "WAVE-OPEN", "WAVE-CLOSE"})
AGENT_TYPES = frozenset({"CLAIM", "RELEASE", "STATUS", "QUESTION", "BLOCKER", "READY",
                         "RESEARCH", "RESULT", "DONE", "REMOVED"})
TYPES = COORDINATOR_TYPES | AGENT_TYPES
DEPLOY_FIELDS = ("agent", "worktree", "branch")

AGENT_ID = re.compile(r"AGT-\d{3}")
WORKTREE = re.compile(r"[a-z0-9][a-z0-9-]*")
ITEM = re.compile(r"M-\d{4}|OPTS-\d{3,}")
HEADER = re.compile(r"## (\S+) \| (\S+) \| (\S+) \| ([A-Z-]+)(?: (\S+))?")


class ForumError(ValueError):
    """Raised when an entry breaks the contract."""


def repo_root() -> pathlib.Path:
    """Return the main checkout's root, which holds the live forum, from any worktree."""
    result = subprocess.run(
        ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
        capture_output=True, text=True, check=True,
    )
    return pathlib.Path(result.stdout.strip()).parent


def now_stamp() -> str:
    return datetime.datetime.now().astimezone().isoformat(timespec="seconds")


def format_header(stamp: str, agent: str, worktree: str, entry_type: str,
                  item: str | None) -> str:
    suffix = f" {item}" if item else ""
    return f"## {stamp} | {agent} | {worktree} | {entry_type}{suffix}"


def deployment_fields(lines: list) -> dict:
    fields = {}
    for line in lines:
        key, sep, value = line.partition(":")
        if sep and key.strip() in DEPLOY_FIELDS:
            fields[key.strip()] = value.strip()
    return fields


def validate(agent: str, worktree: str, entry_type: str, item: str | None) -> list:
    problems = []
    if entry_type not in TYPES:
        problems.append(f"unknown type {entry_type!r}")
    if agent == COORDINATOR:
        if worktree != COORDINATOR_WORKTREE:
            problems.append(f"{COORDINATOR} must use worktree name {COORDINATOR_WORKTREE!r}")
        if entry_type in AGENT_TYPES:
            problems.append(f"{COORDINATOR} may not post {entry_type}")
    else:
        if not AGENT_ID.fullmatch(agent):
            problems.append(f"agent ID {agent!r} must look like AGT-007")
        if worktree == COORDINATOR_WORKTREE or not WORKTREE.fullmatch(worktree):
            problems.append(f"worktree name {worktree!r} is not valid")
        if entry_type in COORDINATOR_TYPES:
            problems.append(f"only {COORDINATOR} may post {entry_type}")
    if item is not None and not ITEM.fullmatch(item):
        problems.append(f"item ID {item!r} must look like OPTS-251 or M-0182")
    return problems


def validate_deploy_body(message: str) -> list:
    fields = deployment_fields(message.splitlines())
    problems = [f"DEPLOY body needs a '{name}:' line"
                for name in DEPLOY_FIELDS if name not in fields]
    if "agent" in fields and not AGENT_ID.fullmatch(fields["agent"]):
        problems.append(f"DEPLOY agent {fields['agent']!r} must look like AGT-007")
    return problems


def read_forum(root: pathlib.Path) -> str:
    path = root / FORUM_RELPATH
    return path.read_text(encoding="utf-8") if path.exists() else ""


def entries(text: str):
    """Yield (header match, body lines) for each well-formed entry."""
    current, body = None, []
    for line in text.splitlines():
        if line.startswith("## "):
            if current is not None:
                yield current, body
            current, body = HEADER.fullmatch(line), []
        elif current is not None:
            body.append(line)
    if current is not None:
        yield current, body


def find_deploy_agent(root: pathlib.Path, worktree: str) -> str | None:
    """Return the agent ID from the latest DEPLOY entry for `worktree`, if any."""
    agent = None
    for header, body in entries(read_forum(root)):
        if header.group(4) == "DEPLOY":
            fields = deployment_fields(body)
            if fields.get("worktree") == worktree:
                agent = fields.get("agent")
    return agent


def create_from_template(root: pathlib.Path) -> pathlib.Path:
    path = root / FORUM_RELPATH
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text((root / TEMPLATE_RELPATH).read_text(encoding="utf-8"), encoding="utf-8")
    return path


def post(root: pathlib.Path, agent: str, worktree: str, entry_type: str,
         item: str | None, message: str) -> str:
    """Append one entry to the forum and return its header line."""
    problems = validate(agent, worktree, entry_type, item)
    if entry_type == "DEPLOY":
        problems += validate_deploy_body(message)
    if not message.strip():
        problems.append("message is empty")
    if problems:
        raise ForumError("; ".join(problems))

    header = format_header(now_stamp(), agent, worktree, entry_type, item)
    path = root / FORUM_RELPATH
    if not path.exists():
        create_from_template(root)
    text = path.read_text(encoding="utf-8").rstrip("\n")
    path.write_text(f"{text}\n\n{header}\n\n{message.strip()}\n", encoding="utf-8")
    return header


def lint(root: pathlib.Path) -> list:
    problems = []
    for number, line in enumerate(read_forum(root).splitlines(), 1):
        if not line.startswith("## "):
            continue
        match = HEADER.fullmatch(line)
        if not match:
            problems.append(f"line {number}: malformed header")
            continue
        stamp, agent, worktree, entry_type, item = match.groups()
        try:
            datetime.datetime.fromisoformat(stamp)
        except ValueError:
            problems.append(f"line {number}: bad datetime {stamp!r}")
        problems += [f"line {number}: {p}"
                     for p in validate(agent, worktree, entry_type, item)]
    return problems


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Agent forum helper.")
    commands = parser.add_subparsers(dest="command", required=True)
    post_cmd = commands.add_parser("post", help="append an entry")
    post_cmd.add_argument("--agent", required=True, help="AGT-NNN, or COORD")
    post_cmd.add_argument("--worktree", required=True, help="topic of the worktree (opts-wt-<topic>), or main for the main checkout")
    post_cmd.add_argument("--type", required=True, dest="entry_type")
    post_cmd.add_argument("--item", help="planning item ID, e.g. OPTS-251 or M-0182")
    post_cmd.add_argument("--message", help="entry body; stdin is read when omitted")
    commands.add_parser("lint", help="check every header in the forum")
    return parser


def main(argv: list | None = None) -> int:
    args = build_parser().parse_args(argv)
    root = repo_root()
    if args.command == "lint":
        problems = lint(root)
        for problem in problems:
            print(f"forum: {problem}", file=sys.stderr)
        if not problems:
            print("Forum headers are valid.")
        return 1 if problems else 0

    message = args.message if args.message is not None else sys.stdin.read()
    try:
        header = post(root, args.agent, args.worktree, args.entry_type, args.item, message)
    except ForumError as exc:
        print(f"forum: {exc}", file=sys.stderr)
        return 2
    print(f"Posted: {header}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
