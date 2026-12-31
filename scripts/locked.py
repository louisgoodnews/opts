#!/usr/bin/env python3
"""Runs any command under the shared build lock (CLAUDE.md section 4), in the caller's folder.

Usage: python3 scripts/locked.py cargo test -p opts-l10n
The lock is the one local_ci.py takes: OPTS_BUILD_LOCK, else <git common dir>/prflow/build.lock.
If the caller already holds it (OPTS_BUILD_LOCK_HELD set), the command runs without locking again.
The command always gets OPTS_BUILD_LOCK_HELD=1, so a nested local_ci.py does not wait for its parent.
Exit code: the command's own. 2 when no command is given, 127 when it cannot be started.
"""
from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from prflow.lock import build_lock, build_lock_file  # noqa: E402

HELD = "OPTS_BUILD_LOCK_HELD"


def main(argv: list[str]) -> int:
    if not argv:
        print("locked.py: no command given (usage: python3 scripts/locked.py cargo test -p NAME)",
              file=sys.stderr)
        return 2
    env = {**os.environ, HELD: "1"}
    if os.environ.get(HELD):
        return _run(argv, env)
    with build_lock(build_lock_file(ROOT), on_wait=_announce_wait):
        return _run(argv, env)


def _announce_wait() -> None:
    print("locked.py: waiting for the build lock held by another build...", file=sys.stderr, flush=True)


def _run(argv: list[str], env: dict[str, str]) -> int:
    args = [sys.executable, *argv[1:]] if argv[0] == "python3" else argv
    try:
        proc = subprocess.Popen(args, env=env)
    except OSError as error:
        print(f"locked.py: cannot start {argv[0]}: {error}", file=sys.stderr)
        return 127
    return _wait(proc)


def _wait(proc: subprocess.Popen) -> int:
    try:
        code = proc.wait()
    except KeyboardInterrupt:
        # The terminal sends Ctrl-C to the child as well; let it stop, and stop it if it does not.
        try:
            code = proc.wait(timeout=30)
        except subprocess.TimeoutExpired:
            proc.terminate()
            code = proc.wait()
    return code if code >= 0 else 128 - code  # killed by a signal: the shell's 128 + signal number


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
