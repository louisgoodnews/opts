#!/usr/bin/env python3
"""Unit tests for sdk/blender_detect.py, run against fake executables (no Blender needed)."""
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "sdk"))

import blender_detect as bd  # noqa: E402


@unittest.skipIf(os.name == "nt", "the fake executables are POSIX shell scripts")
class DetectTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)

    def fake(self, body):
        path = self.folder / "blender"
        path.write_text("#!/bin/sh\n" + body + "\n", encoding="utf-8")
        path.chmod(0o755)
        return str(path)

    def printing(self, line):
        return self.fake(f"[ \"$1\" = --version ] || exit 9\necho '{line}'\necho '\tbuild date: x'")

    def test_record_from_environment_variable_has_no_path(self):
        path = self.printing("Blender 4.5.18 LTS")
        with mock.patch.dict(os.environ, {bd.ENV_VAR: path}):
            record = bd.detect()
        self.assertEqual(set(record), {"blender_version", "supported", "path_hash"})
        self.assertEqual(record["blender_version"], "4.5.18")
        self.assertIs(record["supported"], True)
        self.assertRegex(record["path_hash"], r"^[0-9a-f]{64}$")
        self.assertNotIn(str(self.folder), json.dumps(record))

    def test_explicit_path_wins_over_environment(self):
        path = self.printing("Blender 4.5")
        with mock.patch.dict(os.environ, {bd.ENV_VAR: str(self.folder / "absent")}):
            self.assertEqual(bd.detect(path)["blender_version"], "4.5.0")

    def test_missing_binary(self):
        with mock.patch.dict(os.environ, clear=True):
            self.assertRaises(bd.BlenderNotFoundError, bd.detect)
        self.assertRaises(bd.BlenderNotFoundError, bd.detect, str(self.folder / "absent"))

    def test_unparsable_output_and_failing_run(self):
        for body in ("echo hello", "echo 'Blender 4.2.1'; exit 1"):
            with self.subTest(body=body):
                self.assertRaises(bd.BlenderVersionUnparsableError, bd.detect, self.fake(body))

    def test_range_bounds(self):
        for line in ("Blender 4.4.9", "Blender 4.6.0"):
            with self.subTest(line=line):
                self.assertRaises(bd.BlenderUnsupportedVersionError, bd.detect, self.printing(line))
        for line in ("Blender 4.5.0", "Blender 4.5.99"):
            with self.subTest(line=line):
                self.assertTrue(bd.detect(self.printing(line))["supported"])

    def test_timeout(self):
        path = self.fake("exec sleep 5")
        self.assertRaises(bd.BlenderTimeoutError, bd.detect, path, timeout=0.2)


if __name__ == "__main__":
    unittest.main()
