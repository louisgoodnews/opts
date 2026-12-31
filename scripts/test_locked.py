#!/usr/bin/env python3
"""Tests of `scripts/locked.py` on a real repository with two worktrees in a temporary folder: the
commands of two worktrees do not overlap, the exit code and the folder are the command's own, a nested
call does not hang, the wait is announced, and an empty command is refused. Run: python3 scripts/test_locked.py"""
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(ROOT / "scripts"))
from prflow.lock import build_lock  # noqa: E402

PY = sys.executable
TIMEOUT = 120  # seconds; a hang fails the test instead of stalling the run
# Records start and end (time.time) of a command that holds the lock for about half a second.
PROBE = ("import sys, time; start = time.time(); time.sleep(0.5); "
         "open(sys.argv[1], 'a').write(f'{sys.argv[2]} {start!r} {time.time()!r}\\n')")


def clean_env(**extra) -> dict[str, str]:
    """The environment without the lock variables or git variables a hook or runner may have set."""
    base = {k: v for k, v in os.environ.items()
            if k not in ("OPTS_BUILD_LOCK", "OPTS_BUILD_LOCK_HELD") and not k.startswith("GIT_")}
    return {**base, **extra}


def git(cwd, *args):
    return subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@example.com", *args],
                          cwd=cwd, env=clean_env(), check=True, capture_output=True, text=True).stdout


class LockedCommandTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.base = Path(self.tmp.name)
        self.repo = self.base / "repo"
        (self.repo / "scripts").mkdir(parents=True)
        shutil.copy(ROOT / "scripts" / "locked.py", self.repo / "scripts" / "locked.py")
        shutil.copytree(ROOT / "scripts" / "prflow", self.repo / "scripts" / "prflow",
                        ignore=shutil.ignore_patterns("__pycache__"))
        git(self.repo, "init", "-q")
        git(self.repo, "add", "-A")
        git(self.repo, "commit", "-q", "-m", "Add the wrapper")
        self.wt_a, self.wt_b = self.base / "wt-a", self.base / "wt-b"
        git(self.repo, "worktree", "add", "-q", "-b", "agent/a", str(self.wt_a))
        git(self.repo, "worktree", "add", "-q", "-b", "agent/b", str(self.wt_b))
        self.log = self.base / "timing.log"

    def tearDown(self):
        self.tmp.cleanup()

    def locked(self, cwd, *args, env=None, timeout=TIMEOUT):
        """Runs scripts/locked.py of the worktree `cwd` with `args`; returns the completed process."""
        return subprocess.run([PY, "scripts/locked.py", *args], cwd=cwd,
                              env=env or clean_env(), capture_output=True, text=True, timeout=timeout)

    def test_two_worktrees_do_not_overlap(self):
        procs = [subprocess.Popen([PY, "scripts/locked.py", PY, "-c", PROBE, str(self.log), name],
                                  cwd=wt, env=clean_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                  text=True) for wt, name in ((self.wt_a, "a"), (self.wt_b, "b"))]
        for proc in procs:
            proc.communicate(timeout=TIMEOUT)
            self.assertEqual(proc.returncode, 0)
        spans = sorted((float(s), float(e), n) for n, s, e in
                       (line.split() for line in self.log.read_text(encoding="utf-8").splitlines()))
        self.assertEqual(len(spans), 2)
        first, second = spans
        self.assertLessEqual(first[1], second[0], f"overlap: {spans}")
        self.assertTrue((self.repo / ".git" / "prflow" / "build.lock").exists())  # the shared lock file

    def test_exit_code_is_passed_on(self):
        done = self.locked(self.wt_a, PY, "-c", "raise SystemExit(7)")
        self.assertEqual(done.returncode, 7)

    def test_command_runs_in_the_callers_folder(self):
        done = self.locked(self.wt_b, PY, "-c", "import os; print(os.getcwd())")
        self.assertEqual(done.returncode, 0)
        self.assertEqual(Path(done.stdout.strip()).resolve(), self.wt_b.resolve())

    def test_nested_call_does_not_hang(self):
        inner = f"import subprocess, sys; subprocess.run([sys.executable, 'scripts/locked.py', sys.executable, '-c', 'print(42)'], check=True, timeout=60)"
        done = self.locked(self.wt_a, PY, "-c", inner)
        self.assertEqual(done.returncode, 0, done.stderr)

    def test_a_caller_that_holds_the_lock_runs_without_waiting(self):
        with build_lock(self.repo / ".git" / "prflow" / "build.lock"):
            done = self.locked(self.wt_a, PY, "-c", "print('ran')",
                               env=clean_env(OPTS_BUILD_LOCK_HELD="1"), timeout=60)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("ran", done.stdout)

    def test_the_wait_is_announced_once(self):
        with build_lock(self.repo / ".git" / "prflow" / "build.lock"):
            proc = subprocess.Popen([PY, "scripts/locked.py", PY, "-c", "print('ran')"], cwd=self.wt_a,
                                    env=clean_env(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            time.sleep(1.0)
            self.assertIsNone(proc.poll(), "the command ran while the lock was held")
        out, err = proc.communicate(timeout=TIMEOUT)
        self.assertEqual(proc.returncode, 0, err)
        self.assertEqual(out.strip(), "ran")
        self.assertEqual(err.count("waiting for the build lock"), 1)

    def test_empty_command_exits_with_2(self):
        done = self.locked(self.wt_a)
        self.assertEqual(done.returncode, 2)
        self.assertIn("no command", done.stderr)

    def test_a_missing_program_exits_with_127(self):
        done = self.locked(self.wt_a, "opts-no-such-program-xyz")
        self.assertEqual(done.returncode, 127)


if __name__ == "__main__":
    unittest.main()
