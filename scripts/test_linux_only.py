#!/usr/bin/env python3
"""Tests of the scripts that start the game with throw-away XDG_* folders (OPTS-198). With a faked
system name other than Linux they exit with code 2, name Linux, and create no folder and start no
program, also without arguments. `streaming-perf.py analyse` keeps working on every system.
The system name is faked with a `uname` on the PATH (shell scripts) and with platform.system()
patched in a child Python (Python scripts). Run: python3 scripts/test_linux_only.py"""
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)
SCRIPTS = ROOT / "scripts"
SHELL_ARGS = {  # the script and the arguments a caller gives it
    "instancing-bench.sh": ["t", "off", "map", "-", "veh.bus"],
    "shadow-cull-bench.sh": ["t", "map", "-", "veh.bus"],
    "visual-ab.sh": ["t", "map", "veh.bus"],
    "visual-shot.sh": ["t", "map", "veh.bus"],
}
# Python: the script and the arguments; `analyse` does not start the game and must keep working.
PYTHON_ARGS = {"setvars-check.py": ["graphics.x=1"], "streaming-perf.py": ["run", "t", "map"]}
WRAPPER = """
import platform, runpy, sys
platform.system = lambda: {system!r}
sys.argv = {argv!r}
runpy.run_path({script!r}, run_name="__main__")
"""
FAKE_GAME = "#!/bin/sh\ntouch {marker}\n"  # records that a program was started
FAKE_UNAME = "#!/bin/sh\necho Darwin\n"


def sandbox(test):
    """A temporary folder with an empty HOME and TMPDIR below the scratch area."""
    tmp = Path(tempfile.mkdtemp(dir=_SCRATCH))
    test.addCleanup(shutil.rmtree, tmp, ignore_errors=True)
    for name in ("home", "tmpdir"):
        (tmp / name).mkdir()
    return tmp


class ShellScripts(unittest.TestCase):
    """The shell scripts, run by bash with a fake Darwin `uname` on the PATH."""

    def run_shell(self, script, args):
        tmp = sandbox(self)
        bindir, marker = tmp / "bin", tmp / "started"
        bindir.mkdir()
        for name, text in (("uname", FAKE_UNAME), ("game", FAKE_GAME.format(marker=shlex.quote(str(marker))))):
            (bindir / name).write_text(text, encoding="utf-8")
            (bindir / name).chmod(0o755)
        game = str(bindir / "game")
        env = {**os.environ, "HOME": str(tmp / "home"), "TMPDIR": str(tmp / "tmpdir"),
               "PATH": f"{bindir}{os.pathsep}{os.environ['PATH']}", "OPTS_BIN": game, "OPTS_CLI": game,
               "DECODER_CACHE": str(tmp / "cache")}
        try:
            done = subprocess.run([shutil.which("bash"), str(SCRIPTS / script), *args], env=env,
                                  capture_output=True, text=True, encoding="utf-8", errors="replace",
                                  timeout=20, check=False, cwd=tmp)
        except subprocess.TimeoutExpired:
            self.fail(f"{script} still ran after 20 s with a faked Darwin: it did not stop before its work")
        return done, tmp

    def assert_refused(self, script, args):
        done, tmp = self.run_shell(script, args)
        self.assertEqual(done.returncode, 2, done.stderr)
        self.assertIn("needs Linux", done.stderr)
        self.assertEqual(list((tmp / "home").iterdir()), [], "a folder was created below HOME")
        self.assertEqual(list((tmp / "tmpdir").iterdir()), [], "a temporary folder was created")
        self.assertFalse((tmp / "started").exists(), "the game or a tool was started")

    @unittest.skipUnless(os.name != "nt" and shutil.which("bash"),
                         "the shell scripts run under bash; the fake uname is a POSIX shell script")
    def test_every_shell_script_stops_with_arguments(self):
        for script, args in SHELL_ARGS.items():
            with self.subTest(script=script):
                self.assert_refused(script, args)

    @unittest.skipUnless(os.name != "nt" and shutil.which("bash"),
                         "the shell scripts run under bash; the fake uname is a POSIX shell script")
    def test_every_shell_script_stops_without_arguments(self):
        for script in SHELL_ARGS:
            with self.subTest(script=script):
                self.assert_refused(script, [])


class PythonScripts(unittest.TestCase):
    """The Python scripts, run as __main__ in a child process whose platform.system() is patched."""

    def run_python(self, script, args, system):
        tmp = sandbox(self)
        env = {**os.environ, "HOME": str(tmp / "home"), "USERPROFILE": str(tmp / "home"),
               "OPTS_BIN": str(tmp / "no-such-game"), "DECODER_CACHE": str(tmp / "cache")}
        code = WRAPPER.format(system=system, argv=[str(SCRIPTS / script), *args], script=str(SCRIPTS / script))
        done = subprocess.run([sys.executable, "-c", code], env=env, cwd=tmp, capture_output=True,
                              text=True, encoding="utf-8", errors="replace", timeout=60, check=False)
        return done, tmp

    def test_every_python_script_stops_on_other_systems(self):
        for script, args in PYTHON_ARGS.items():
            for system in ("Darwin", "Windows"):
                with self.subTest(script=script, system=system):
                    done, tmp = self.run_python(script, args, system)
                    self.assertEqual(done.returncode, 2, done.stderr)
                    self.assertIn("needs Linux", done.stderr)
                    self.assertIn(system, done.stderr)
                    self.assertEqual(list((tmp / "home").iterdir()), [], "a folder was created below HOME")

    def test_the_check_does_not_stop_a_linux_run(self):
        for script, args in PYTHON_ARGS.items():
            with self.subTest(script=script):
                done, _ = self.run_python(script, args, "Linux")
                self.assertNotEqual(done.returncode, 2, done.stderr)
                self.assertNotIn("needs Linux", done.stderr)

    def test_analyse_works_on_every_system(self):
        for system in ("Darwin", "Windows"):
            with self.subTest(system=system):
                tmp = sandbox(self)
                trace = tmp / "trace.jsonl"
                trace.write_text("".join(f'{{"f": {i}, "dt": 16.0, "s": {{}}}}\n' for i in range(3)),
                                 encoding="utf-8")
                done, _ = self.run_python("streaming-perf.py", ["analyse", str(trace)], system)
                self.assertEqual(done.returncode, 0, done.stderr)
                self.assertIn('"frames": 3', done.stdout)


if __name__ == "__main__":
    unittest.main()
