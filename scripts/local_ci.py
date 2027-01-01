#!/usr/bin/env python3
"""OPTS local CI: runs the check modules in scripts/ci/checks/ and logs every command.

Runs on Linux, macOS and Windows with Python 3.11 or newer. `scripts/local-ci.sh` and
`scripts/local-ci.ps1` start this file. What each module checks, and how to add one, is in
scripts/ci/README.md.

Without options the `fast` and `build` groups run, on and for the system of this machine.
`--changed` runs only what the diff against origin/master touches (OPTS-232); `--tier commit` is the
commit tier without tests (OPTS-235). Non-building modules run beside the build chain (OPTS-231).
Exit code: 0 passed, 1 a module failed (or was skipped with --strict), 2 wrong usage.
Logs: target/local-ci/<time>/<module>.log and summary.txt; target/local-ci/latest names the run.
"""
import argparse
import os
import platform
import subprocess
import sys
import time
from pathlib import Path

if sys.version_info < (3, 11):
    sys.exit(f"local-ci: Python 3.11 or newer is needed, this is {platform.python_version()}")

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
sys.path.insert(0, str(ROOT / "scripts"))
import cilib  # noqa: E402
import changed  # noqa: E402
import crosstools  # noqa: E402
import evidence  # noqa: E402
import runner  # noqa: E402
import skipcount  # noqa: E402
from runner import Module, echo, shown  # noqa: E402

# The two variables are for test_local_ci.py.
CHECKS_DIR = Path(os.environ.get("CI_CHECKS_DIR", ROOT / "scripts" / "ci" / "checks"))
LOG_ROOT = Path(os.environ.get("CI_LOG_ROOT", ROOT / "target" / "local-ci"))


def arguments(argv: list[str]) -> tuple[argparse.ArgumentParser, argparse.Namespace]:
    parser = argparse.ArgumentParser(prog="local-ci", description=__doc__, allow_abbrev=False,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    pick = parser.add_mutually_exclusive_group()
    pick.add_argument("--fast", action="store_true", help="only the `fast` group (nothing is compiled)")
    pick.add_argument("--all", action="store_true", help="also the `os` and `extra` groups")
    pick.add_argument("--only", type=names, metavar="A,B", help="only these modules, from any group")
    pick.add_argument("--changed", action="store_true", help="only what the diff against the base touches (OPTS-232)")
    parser.add_argument("--base", metavar="REF", help="the base for --changed (default origin/master, else master)")
    parser.add_argument("--tier", choices=("merge", "commit"), default="merge",
                        help="with --changed: merge (default) or commit, the commit tier without tests (OPTS-235)")
    parser.add_argument("--os", type=names, metavar="A,B", help="also check the workspace for these systems: "
                        f"{', '.join(crosstools.OS_TARGETS)}, all, or any Rust target name")
    parser.add_argument("--skip", type=names, default=[], metavar="A,B", help="leave these modules out")
    parser.add_argument("--fail-fast", action="store_true", help="stop after the first failing module")
    parser.add_argument("--strict", action="store_true", help="a skipped module fails the run")
    parser.add_argument("--serial", action="store_true", help="one module after another (for measuring, OPTS-231)")
    parser.add_argument("--list", action="store_true", help="print the modules and exit")
    options = parser.parse_args(argv)
    if (options.base or options.tier != "merge") and not options.changed:
        parser.error("--base and --tier need --changed")
    return parser, options


def names(text: str) -> list[str]:
    return [part.strip() for part in text.split(",") if part.strip()]


def os_targets(systems: list[str]) -> list[str]:
    """The Rust targets of `--os`; raises ValueError for a name that is neither system nor target."""
    found: list[str] = []
    for system in systems:
        if system == "all":
            found += crosstools.OS_TARGETS.values()
        elif system in crosstools.OS_TARGETS:
            found.append(crosstools.OS_TARGETS[system])
        elif system.count("-") >= 2:
            found.append(system)
        else:
            raise ValueError(f"unknown system '{system}'")
    return list(dict.fromkeys(found))


def select(modules: list[Module], options: argparse.Namespace) -> list[Module]:
    """The modules of this run. A misspelt name is an error: it must not pass by checking nothing."""
    for name in [*(options.only or []), *options.skip]:
        if not any(m.named_in([name]) for m in modules):
            raise ValueError(f"no module named '{name}'")
    groups = {"fast"} if options.fast else {"fast", "build"}
    if options.all:
        groups |= {"os", "extra"}
    chosen = [m for m in modules if (m.named_in(options.only) if options.only is not None else m.group in groups)
              or (options.os and m.group == "os")]
    chosen = [m for m in chosen if not m.named_in(options.skip)]
    if not chosen:
        raise ValueError("the options leave no module to run")
    return chosen


def summarize(report, chosen: list[Module], done: dict, options, commit: str, begin: float,
              inner: dict) -> int:
    """Writes the summary. An interrupted run (modules without a result) is a failure, never a pass.
    `inner` names the tests a module skipped inside its run (OPTS-244); they fail nothing."""
    results = [done[m.name][0] for m in chosen if m.name in done]
    rows = [done[m.name][1] for m in chosen if m.name in done]
    not_run = [m for m in chosen if m.name not in done]
    failed, skipped = results.count("FAIL"), results.count("SKIP")
    bad = failed > 0 or bool(not_run) or (options.strict and skipped > 0)
    report("", "=== Summary ===", *rows,
           *(skipcount.summary_line(m.name, inner[m.name]) for m in chosen if inner.get(m.name)))
    if not_run:
        report(f"not run: {' '.join(m.name for m in not_run)}")
    if skipped:
        report(f"{skipped} module(s) skipped: not checked. The log names the missing tool.")
    report(f"Local CI {'FAILED' if bad else 'PASSED'} in {time.monotonic() - begin:.0f} s: "
           f"{failed} failed, {skipped} skipped, commit {commit[:8]}")
    return 1 if bad else 0


class Report:
    """Keeps lines in summary.txt first, then prints them: the file is complete even if the console fails."""

    def __init__(self, folder: Path):
        self.path = folder / "summary.txt"

    def __call__(self, *lines: str) -> None:
        with self.path.open("a", encoding="utf-8") as file:
            for line in lines:
                file.write(line + "\n")
                echo(line)


def run_all(chosen: list[Module], options: argparse.Namespace, targets: list[str], extra_env: dict[str, str],
            lines: list[str]) -> int:
    folder = LOG_ROOT / f"{time.strftime('%Y%m%dT%H%M%SZ', time.gmtime())}-{os.getpid()}"
    folder.mkdir(parents=True)
    (LOG_ROOT / "latest").write_text(f"{folder}\n", encoding="utf-8")
    report = Report(folder)
    commit = cilib.output(["git", "rev-parse", "HEAD"])
    changes = len(cilib.output(["git", "status", "--porcelain"]).splitlines())
    report("=== OPTS local CI ===",
           f"commit:   {commit} ({cilib.output(['git', 'rev-parse', '--abbrev-ref', 'HEAD'])})",
           f"changes:  {changes} uncommitted path(s)",
           f"started:  {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}",
           f"system:   {platform.system()} {platform.machine()}, Python {platform.python_version()}",
           f"rust:     {cilib.output(['rustc', '--version']) or 'not installed'}",
           *lines, f"modules:  {' '.join(m.name for m in chosen)}", f"logs:     {shown(folder)}")
    # UTF-8 everywhere: Windows would read and print the project's files in its own code page.
    env = {**os.environ, **extra_env, "PYTHONUTF8": "1", "PYTHONUNBUFFERED": "1"}
    env.pop("CI_OS_TARGETS", None)
    if targets:
        env["CI_OS_TARGETS"] = ",".join(targets)
    # OPTS-234: the merge tier of a clean commit may reuse the hook's evidence for the same tree.
    reuse = None
    if options.changed and options.tier == "merge" and changes == 0:
        tree = evidence.tree_of()
        reuse = lambda module: evidence.covering_line(ROOT, tree) if module.name in evidence.REUSABLE else ""  # noqa: E731
    ctx = runner.Context(env, folder, serial=options.serial, fail_fast=options.fail_fast,
                         held=bool(os.environ.get("OPTS_BUILD_LOCK_HELD")), reuse=reuse)
    begin = time.monotonic()
    try:
        runner.run_modules(chosen, ctx)
    finally:
        # The summary is written even when the run is interrupted (OPTS-229): finally, not after the loop.
        code = summarize(report, chosen, ctx.done, options, commit, begin, ctx.inner)
    return code


def main(argv: list[str]) -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    parser, options = arguments(argv)
    modules = [Module(path) for path in sorted(CHECKS_DIR.glob("*.py"))]
    if options.list:
        for m in modules:
            print(f"{m.name:<20} {m.group:<6} {m.desc:<62} {m.mirrors}")
        return 0
    extra_env, lines, os_all = {}, [], False
    try:
        if options.changed:
            chosen, extra_env, lines, os_all = changed.select(modules, options, ROOT)
        else:
            chosen = select(modules, options)
        targets = os_targets(options.os or (["all"] if os_all else []))
    except ValueError as error:
        parser.error(str(error))
    return run_all(chosen, options, targets, extra_env, lines)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
