"""Runs `scripts/local-ci.sh` on one exact commit and records what it proved.

A gate result counts only when all of these hold: the worktree's HEAD is the commit asked for, the
tracked tree is clean, the script exits 0, its summary says PASSED for that commit, and no module
failed. Skipped modules are listed, because a skipped module checked nothing.
"""
from __future__ import annotations

import os
import pathlib
import re
import subprocess
import sys
from dataclasses import dataclass, field

from . import git, store
from .lock import build_lock


class GateError(RuntimeError):
    """The gate could not run on the commit asked for: a precondition failed."""


_SUMMARY = re.compile(
    r"^Local CI (PASSED|FAILED) in \S+ s: (\d+) failed, (\d+) skipped, commit ([0-9a-f]{7,40})\s*$",
    re.M,
)
_MODULE = re.compile(r"^(PASS|FAIL|SKIP)\s+(\S+)", re.M)


@dataclass
class Summary:
    passed: bool
    sha: str
    failed: int
    failed_modules: list[str] = field(default_factory=list)
    skipped_modules: list[str] = field(default_factory=list)
    line: str = ""


def parse_log(text: str) -> Summary | None:
    """Read the summary and the per-module lines that local-ci.sh prints at the end of a run."""
    matches = list(_SUMMARY.finditer(text))
    if not matches:
        return None
    match = matches[-1]  # one run prints one summary; the last one is the run's own
    modules = _MODULE.findall(text)
    return Summary(
        passed=match.group(1) == "PASSED",
        sha=match.group(4),
        failed=int(match.group(2)),
        failed_modules=[name for kind, name in modules if kind == "FAIL"],
        skipped_modules=[name for kind, name in modules if kind == "SKIP"],
        line=match.group(0).strip(),
    )


def judge(exit_code: int, summary: Summary | None, sha: str) -> bool:
    """The rule a gate result must meet to count. Pure, so it is tested without running CI."""
    return (
        exit_code == 0
        and summary is not None
        and summary.passed
        and summary.failed == 0
        and not summary.failed_modules
        and sha.startswith(summary.sha)
    )


MODES = {
    # The commit tier (OPTS-235) is the gate of `advance`: modules 10 to 50 and 70, without tests, plus
    # the test binaries of the changed packages (60 compiles them, runs nothing). It never decides a merge.
    "commit": ["--changed", "--tier", "commit"],
    # The merge check (OPTS-232, CLAUDE.md section 2): every module the diff touches, the tests of the
    # selected packages (the workspace when a manifest, lockfile or shared crate changed), and the other
    # systems when CLAUDE.md section 4 asks for them. --strict: a module that could not run fails the gate.
    "merge": ["--changed", "--strict"],
}


def gate_command(mode: str) -> list[str]:
    """The same Python runner on every OS: local-ci.sh and local-ci.ps1 only start it."""
    return [sys.executable, "scripts/local_ci.py", *MODES[mode]]


def run_gate(
    worktree: pathlib.Path,
    sha: str,
    mode: str,
    lock_file: pathlib.Path,
    log_dir: pathlib.Path,
) -> dict:
    """Run the gate for `mode` ("merge" or "commit") on `sha`, one build at a time (`lock_file`)."""
    if mode not in MODES:
        raise GateError(f"unknown gate mode {mode!r}")
    if git.head_sha(worktree) != sha:
        raise GateError(f"{worktree} has HEAD {git.head_sha(worktree)[:12]}, not {sha[:12]}")
    if not git.is_clean(worktree):
        raise GateError(f"{worktree} has uncommitted tracked changes; the gate checks commits only")

    log_dir.mkdir(parents=True, exist_ok=True)
    started = store.now()
    log = log_dir / f"{sha[:12]}-{mode}-{started.replace(':', '')}.log"
    with build_lock(lock_file), log.open("w", encoding="utf-8") as out:
        # The runner would wait for this lock itself (OPTS-229): this run already holds it.
        proc = subprocess.run(
            gate_command(mode),
            cwd=str(worktree),
            stdout=out,
            stderr=subprocess.STDOUT,
            env={**os.environ, "OPTS_BUILD_LOCK_HELD": "1"},
        )
    summary = parse_log(log.read_text(encoding="utf-8", errors="replace"))
    result = {
        "sha": sha,
        "mode": mode,
        "exit_code": proc.returncode,
        "passed": judge(proc.returncode, summary, sha),
        "started": started,
        "finished": store.now(),
        "command": " ".join(gate_command(mode)),
        "log": str(log),
        "summary": summary.line if summary else "no summary line: the run did not finish",
        "failed_modules": summary.failed_modules if summary else [],
        "skipped_modules": summary.skipped_modules if summary else [],
    }
    return result
