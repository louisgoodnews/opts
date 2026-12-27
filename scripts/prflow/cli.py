"""Command line for the local PR lifecycle. Exit codes: 0 done, 1 refused (a rule or a gate
failed), 2 the tool could not run (not a git repository, no `gh` login, bad arguments)."""
from __future__ import annotations

import argparse
import json
import os
import pathlib
import sys

from . import git, gate, lifecycle
from .gh import GitHub, GitHubError

EXIT_DONE, EXIT_REFUSED, EXIT_ERROR = 0, 1, 2


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="pr-lifecycle",
        description="Local pull request lifecycle, gated by scripts/local_ci.py on the exact commit.",
    )
    parser.add_argument("--branch", help="the branch (default: the current branch)")
    parser.add_argument("--path", type=pathlib.Path, default=pathlib.Path("."),
                        help="any path inside the repository (default: the current directory)")
    parser.add_argument("--dry-run", action="store_true",
                        help="check everything and show the planned GitHub writes; write nothing")
    parser.add_argument("--json", action="store_true", help="print machine-readable output")
    commands = parser.add_subparsers(dest="command", required=True)

    opened = commands.add_parser("open", help="open a draft pull request for a pushed branch")
    opened.add_argument("--title", required=True)
    opened.add_argument("--body-file", type=pathlib.Path, required=True)

    commands.add_parser("advance", help="run the commit gate; on a pass, take the pull request out of draft")

    merged = commands.add_parser("merge", help="run the merge gate on the head and merge it")
    merged.add_argument("--confirm", help="the first 12 characters of the head commit that will be merged")
    merged.add_argument("--allow-skip", action="append", default=[], metavar="MODULE",
                        help="a skipped module that is accepted (name each one)")

    rejected = commands.add_parser("reject", help="close the pull request and record why")
    rejected.add_argument("--reason", required=True)

    commands.add_parser("status", help="the record, and the live pull request state")
    commands.add_parser("list", help="every branch with a record")
    return parser


def _emit(args, payload: dict, lines: list[str]) -> None:
    if args.json:
        print(json.dumps(payload, indent=2, sort_keys=True))
    else:
        print("\n".join(lines))


def _context(args) -> lifecycle.Context:
    cwd = args.path.resolve()
    branch = args.branch or git.current_branch(cwd)
    owner, repo = git.remote_slug(cwd)
    common = git.common_dir(cwd)
    lock = os.environ.get("OPTS_BUILD_LOCK")
    return lifecycle.Context(
        cwd=cwd,
        branch=branch,
        github=GitHub(owner, repo, dry_run=args.dry_run),
        lock_file=pathlib.Path(lock) if lock else common / "prflow" / "build.lock",
        log_dir=common / "prflow" / "gates",
        dry_run=args.dry_run,
    )


def _run(args) -> int:
    if args.command == "list":
        records = lifecycle.list_records(git.common_dir(args.path.resolve()))
        lines = [f"{r['branch']:<40} {r.get('state', '?'):<9} #{r.get('number') or '-'}" for r in records]
        _emit(args, {"records": records}, lines or ["no pull request records"])
        return EXIT_DONE

    ctx = _context(args)
    if args.command == "status":
        record = lifecycle.status(ctx)
        lines = [f"{ctx.branch}: {record.get('state')}"]
        if record.get("number"):
            lines.append(f"  pull request #{record['number']} {record.get('url') or ''}".rstrip())
        _emit(args, record, lines)
        return EXIT_DONE

    if args.command == "open":
        body = args.body_file.read_text(encoding="utf-8")
        record = lifecycle.open_pr(ctx, args.title, body)
    elif args.command == "advance":
        record = lifecycle.advance(ctx)
    elif args.command == "merge":
        record = lifecycle.merge(ctx, args.confirm, args.allow_skip)
    else:
        record = lifecycle.reject(ctx, args.reason)

    lines = [f"{args.command}: {ctx.branch} is now {record['state']}"]
    if args.dry_run:
        lines.append("dry run: planned GitHub writes:")
        lines += [f"  {w['method']} {w['path']}" for w in ctx.github.planned_writes] or ["  none"]
    _emit(args, dict(record, planned_writes=ctx.github.planned_writes), lines)
    return EXIT_DONE


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        return _run(args)
    except lifecycle.Refused as refused:
        payload = {"ok": False, "problems": refused.problems}
        if args.json:
            print(json.dumps(payload, indent=2))
        else:
            print(f"refused ({args.command}):", file=sys.stderr)
            for problem in refused.problems:
                print(f"  - {problem}", file=sys.stderr)
        return EXIT_REFUSED
    except (git.GitError, gate.GateError, GitHubError, OSError, ValueError) as error:
        print(f"pr-lifecycle: {error}", file=sys.stderr)
        return EXIT_ERROR
