#!/usr/bin/env python3
"""Tests for sdk/blender_run.py and sdk/job_folder.py, run against a fake Blender (no Blender needed).

The fake is a Python stand-in. The first word of the script file says what it does: ``write NAME
TEXT``, ``exit N``, ``sleep S``, ``spawn S`` (starts a child that sleeps and records its pid) or
``link`` (makes a symlink in ``out/``).
"""
import hashlib
import os
import sys
import tempfile
import time
import unittest
from pathlib import Path

_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "sdk"))

import blender_detect as bd  # noqa: E402
import blender_run as br  # noqa: E402
from job_folder import LOG_NAME, UnsafeOutputError, sha256_file  # noqa: E402

FAKE = f"""#!{sys.executable}
import os, subprocess, sys, time
args = sys.argv[1:]
script = args[args.index("--python") + 1]
out = args[args.index("--out") + 1]
words = open(script, encoding="utf-8").read().split()
if words[0] == "write":
    open(os.path.join(out, words[1]), "w", encoding="utf-8").write(" ".join(words[2:]))
elif words[0] == "exit":
    sys.exit(int(words[1]))
elif words[0] == "sleep":
    time.sleep(float(words[1]))
elif words[0] == "spawn":
    child = subprocess.Popen(["sleep", "60"])
    open(os.path.join(out, "child.pid"), "w").write(str(child.pid))
    time.sleep(float(words[1]))
elif words[0] == "link":
    os.symlink(script, os.path.join(out, "evil.glb"))
"""


def _is_running(pid):
    """True when ``pid`` exists and is not a zombie (Linux /proc)."""
    try:
        with open(f"/proc/{pid}/stat", encoding="utf-8") as handle:
            state = handle.read().rsplit(")", 1)[1].split()[0]
    except FileNotFoundError:
        return False
    return state != "Z"


@unittest.skipIf(os.name == "nt", "the fake Blender is a POSIX script")
class BlenderRunTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.fake = self.folder / "blender"
        self.fake.write_text(FAKE, encoding="utf-8")
        self.fake.chmod(0o755)
        self.job_root = self.folder / "jobs"

    def script(self, text):
        path = self.folder / "job.py"
        path.write_text(text, encoding="utf-8")
        return str(path)

    def run_job(self, text, timeout=20.0, **kwargs):
        return br.run_blender(str(self.fake), self.script(text), self.job_root,
                              timeout=timeout, **kwargs)

    def test_successful_run_hashes_executable_script_and_output(self):
        result = self.run_job("write bench.glb hello")
        self.assertEqual(result["exit_code"], 0)
        self.assertFalse(result["timed_out"])
        self.assertEqual(len(result["outputs"]), 1)
        output = result["outputs"][0]
        self.assertEqual(output["sha256"], hashlib.sha256(b"hello").hexdigest())
        self.assertTrue(output["path"].endswith("out/bench.glb"))
        lines = Path(result["hash_log"]).read_text(encoding="utf-8").splitlines()
        roles = [line.split('"role": "')[1].split('"')[0] for line in lines]
        self.assertEqual(roles, ["executable", "script", "output"])
        self.assertEqual(Path(result["hash_log"]).name, LOG_NAME)

    def test_input_file_is_hashed_before_the_run(self):
        data = self.folder / "spec.json"
        data.write_text("{}", encoding="utf-8")
        result = self.run_job("exit 0", inputs=[str(data)])
        lines = Path(result["hash_log"]).read_text(encoding="utf-8").splitlines()
        self.assertIn('"role": "input"', lines[2])
        self.assertIn(sha256_file(data), lines[2])

    def test_nonzero_exit_is_reported_not_raised(self):
        result = self.run_job("exit 3")
        self.assertEqual(result["exit_code"], 3)
        self.assertFalse(result["timed_out"])

    def test_timeout_kills_child_and_grandchild(self):
        result = self.run_job("spawn 60", timeout=1.5)
        self.assertTrue(result["timed_out"])
        self.assertNotEqual(result["exit_code"], 0)
        self.assertLess(result["seconds"], 20)
        pid = int((Path(result["job_dir"]) / "out" / "child.pid").read_text())
        for _ in range(50):
            if not _is_running(pid):
                break
            time.sleep(0.1)
        self.assertFalse(_is_running(pid), "grandchild survived the timeout")

    def test_sleep_within_timeout_is_not_killed(self):
        result = self.run_job("sleep 0.2", timeout=10)
        self.assertFalse(result["timed_out"])
        self.assertEqual(result["exit_code"], 0)

    def test_symlink_in_out_is_refused(self):
        with self.assertRaises(UnsafeOutputError):
            self.run_job("link")

    def test_missing_executable_raises_blender_error(self):
        with self.assertRaises(bd.BlenderNotFoundError):
            br.run_blender(str(self.folder / "nope"), self.script("exit 0"), self.job_root)

    def test_each_run_gets_a_fresh_job_folder(self):
        first = self.run_job("exit 0")
        second = self.run_job("exit 0")
        self.assertNotEqual(first["job_dir"], second["job_dir"])
        self.assertTrue(Path(second["job_dir"], "out").is_dir())

    def test_zero_timeout_is_refused(self):
        with self.assertRaises(ValueError):
            self.run_job("exit 0", timeout=0)

    def test_cli_maps_timeout_to_exit_124(self):
        code = br.main(["--blender", str(self.fake), "--script", self.script("sleep 30"),
                        "--job-root", str(self.job_root), "--timeout", "1"])
        self.assertEqual(code, br.TIMEOUT_EXIT)


if __name__ == "__main__":
    unittest.main()
