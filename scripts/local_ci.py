#!/usr/bin/env python3
"""OPTS local CI: runs the check modules in scripts/ci/checks/ and logs every command.

Runs on Linux, macOS and Windows with Python 3.11 or newer. `scripts/local-ci.sh` and
`scripts/local-ci.ps1` start this file. What each module checks, and how to add one, is in
scripts/ci/README.md.

Without options the `fast` and `build` groups run, on and for the system of this machine.
Exit code: 0 passed, 1 a module failed (or was skipped with --strict), 2 wrong usage.
Logs: target/local-ci/<time>/<module>.log and summary.txt; target/local-ci/latest names the run.
"""
import argparse
import contextlib
import os
import platform
import re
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
import crosstools  # noqa: E402
from prflow.lock import build_lock  # noqa: E402

# The two variables are for test_local_ci.py.
CHECKS_DIR = Path(os.environ.get("CI_CHECKS_DIR", ROOT / "scripts" / "ci" / "checks"))
LOG_ROOT = Path(os.environ.get("CI_LOG_ROOT", ROOT / "target" / "local-ci"))


class Module:
    """One file of the checks folder, with the fields of its header."""

    def __init__(self, path: Path):
        self.path, self.name, self.short = path, path.stem, path.stem.split("-", 1)[-1]
        fields = dict(re.findall(r"^# (desc|group|mirrors|builds): (.+)$", path.read_text(encoding="utf-8"), re.M))
        self.desc, self.group, self.mirrors = (fields.get(k, "") for k in ("desc", "group", "mirrors"))
        # Modules that compile take the build lock; `# builds: yes` marks one outside the build groups.
        self.builds = self.group in ("build", "os") or fields.get("builds") == "yes"

    def named_in(self, names: list[str]) -> bool:
        return self.name in names or self.short in names


def shown(path: Path) -> str:
    """The path as printed: relative to the repository where it lies inside."""
    return path.relative_to(ROOT).as_posix() if path.is_relative_to(ROOT) else str(path)


def names(text: str) -> list[str]:
    return [part.strip() for part in text.split(",") if part.strip()]


def arguments(argv: list[str]) -> tuple[argparse.ArgumentParser, argparse.Namespace]:
    parser = argparse.ArgumentParser(prog="local-ci", description=__doc__, allow_abbrev=False,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    pick = parser.add_mutually_exclusive_group()
    pick.add_argument("--fast", action="store_true", help="only the `fast` group (nothing is compiled)")
    pick.add_argument("--all", action="store_true", help="also the `os` and `extra` groups")
    pick.add_argument("--only", type=names, metavar="A,B", help="only these modules, from any group")
    parser.add_argument("--os", type=names, metavar="A,B", help="also check the workspace for these systems: "
                        f"{', '.join(crosstools.OS_TARGETS)}, all, or any Rust target name")
    parser.add_argument("--skip", type=names, default=[], metavar="A,B", help="leave these modules out")
    parser.add_argument("--fail-fast", action="store_true", help="stop after the first failing module")
    parser.add_argument("--strict", action="store_true", help="a skipped module fails the run")
    parser.add_argument("--list", action="store_true", help="print the modules and exit")
    return parser, parser.parse_args(argv)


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


_console_open = True


def echo(line: str) -> None:
    """Prints a line to the console. A closed or failing console only stops the echo: the logs keep
    every line and the run goes on (ISS-229)."""
    global _console_open
    if not _console_open:
        return
    try:
        print(line, flush=True)
    except (OSError, ValueError):
        _console_open = False


def build_lock_file() -> Path:
    """The lock that runs builds one at a time: OPTS_BUILD_LOCK, else prflow's file in the git common dir."""
    if os.environ.get("OPTS_BUILD_LOCK"):
        return Path(os.environ["OPTS_BUILD_LOCK"])
    common = cilib.output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"])
    return Path(common or ROOT / ".git") / "prflow" / "build.lock"


def run_module(module: Module, log_path: Path, env: dict[str, str], lock_file: Path) -> int:
    """Runs one module under the build lock when it builds; its output goes to the console and to its log.
    A caller that already holds the lock (prflow's gate) sets OPTS_BUILD_LOCK_HELD and is not waited for."""
    holds = module.builds and not os.environ.get("OPTS_BUILD_LOCK_HELD")
    with build_lock(lock_file) if holds else contextlib.nullcontext():
        with log_path.open("wb") as log, subprocess.Popen(
                [sys.executable, str(module.path)], cwd=ROOT, env=env, stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT) as process:
            for line in process.stdout:
                log.write(line)
                echo(line.decode("utf-8", "replace").rstrip("\r\n"))
    return process.returncode


class Report:
    """Keeps lines in summary.txt first, then prints them: the file is complete even if the console fails."""

    def __init__(self, folder: Path):
        self.path = folder / "summary.txt"

    def __call__(self, *lines: str) -> None:
        with self.path.open("a", encoding="utf-8") as file:
            for line in lines:
                file.write(line + "\n")
                echo(line)


def run_modules(chosen: list[Module], options: argparse.Namespace, env: dict[str, str], folder: Path,
                results: list[str], rows: list[str]) -> None:
    """Runs the modules in order; results and rows are filled in as each one ends."""
    lock_file = build_lock_file()
    for index, module in enumerate(chosen, 1):
        echo(f"\n=== [{index}/{len(chosen)}] {module.name}: {module.desc} ===")
        start, log_path = time.monotonic(), folder / f"{module.name}.log"
        code = run_module(module, log_path, env, lock_file)
        results.append({0: "pass", cilib.SKIP: "SKIP"}.get(code, "FAIL"))
        rows.append(f"{results[-1]:<6} {module.name:<20} {time.monotonic() - start:5.0f} s  {shown(log_path)}")
        if results[-1] == "FAIL" and options.fail_fast:
            break


def summarize(report: Report, chosen: list[Module], results: list[str], rows: list[str],
              options: argparse.Namespace, commit: str, begin: float) -> int:
    """Writes the summary. An interrupted run (fewer results than modules) is a failure, never a pass."""
    failed, skipped = results.count("FAIL"), results.count("SKIP")
    not_run = chosen[len(results):]
    bad = failed > 0 or bool(not_run) or (options.strict and skipped > 0)
    report("", "=== Summary ===", *rows)
    if not_run:
        report(f"not run: {' '.join(m.name for m in not_run)}")
    if skipped:
        report(f"{skipped} module(s) skipped: not checked. The log names the missing tool.")
    report(f"Local CI {'FAILED' if bad else 'PASSED'} in {time.monotonic() - begin:.0f} s: "
           f"{failed} failed, {skipped} skipped, commit {commit[:8]}")
    return 1 if bad else 0


def run_all(chosen: list[Module], options: argparse.Namespace, targets: list[str]) -> int:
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
           f"modules:  {' '.join(m.name for m in chosen)}", f"logs:     {shown(folder)}")
    # UTF-8 everywhere: Windows would read and print the project's files in its own code page.
    env = {**os.environ, "PYTHONUTF8": "1", "PYTHONUNBUFFERED": "1"}
    env.pop("CI_OS_TARGETS", None)
    if targets:
        env["CI_OS_TARGETS"] = ",".join(targets)
    results, rows, begin = [], [], time.monotonic()
    try:
        run_modules(chosen, options, env, folder, results, rows)
    finally:
        # The summary is written even when the run is interrupted (ISS-229): finally, not after the loop.
        code = summarize(report, chosen, results, rows, options, commit, begin)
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
    try:
        targets = os_targets(options.os or [])
        chosen = select(modules, options)
    except ValueError as error:
        parser.error(str(error))
    return run_all(chosen, options, targets)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
