#!/usr/bin/env python3
"""Unit tests for scripts/asset_check.py and the module 28-assets (ISS-209). The Khronos validator
is replaced by a fake npm package, so no download is needed; those tests need `node`.
Run: python3 scripts/test_asset_check.py"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(ROOT / "scripts"))
import asset_check as ac  # noqa: E402

# Rejects a file whose length differs from its header, as far as these tests need.
FAKE_VALIDATOR = """
exports.validateBytes = async (b) => {
  const bad = new DataView(b.buffer, b.byteOffset).getUint32(8, true) !== b.length;
  return { issues: { numErrors: bad ? 1 : 0,
    messages: bad ? [{ severity: 0, code: 'FAKE_LENGTH', message: 'length' }] : [] } };
};
"""


class CheckGlbTests(unittest.TestCase):
    def check(self, data=None, **changes):
        return ac.check_glb(data or ac.sample_glb(), {**ac.SAMPLE_EXPECTED, **changes})

    def test_good_file_passes(self):
        self.assertEqual(self.check(), [])

    def test_broken_file_fails_v1(self):
        for data in (b"nonsense", ac.sample_glb()[:-4], b"x" * 40):
            self.assertRegex(self.check(data)[0], "^V1:")

    def test_wrong_counts_fail_v2(self):
        problems = self.check(vertices=8, triangles=4, material_slots=2)
        self.assertEqual([p[:3] for p in problems], ["V2:"] * 3, problems)

    def test_hundred_times_scale_fails_v3(self):
        problems = self.check(ac.sample_glb(scale=100))
        self.assertIn("V3: length (x) is 200.0000 m, expected 2.0 m", problems)

    def test_one_millimetre_is_the_tolerance(self):
        self.assertEqual(self.check(length_m=2.0009), [])
        self.assertRegex(self.check(depth_m=0.502)[0], "^V3: depth")

    def test_incomplete_expectations_are_named(self):
        self.assertRegex(ac.check_glb(ac.sample_glb(), {"vertices": 6})[0], "^expected.json:")


class FixtureTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        self.bench = self.tmp / "assets" / "bench"
        self.bench.mkdir(parents=True)

    def write(self, data):
        (self.bench / "bench.glb").write_bytes(data)
        (self.bench / "expected.json").write_text(json.dumps(ac.SAMPLE_EXPECTED), encoding="utf-8")

    def run_counts(self):
        return ac.main(["counts"], root=self.tmp / "assets")

    def test_good_fixture_passes_and_broken_one_fails(self):
        self.write(ac.sample_glb())
        self.assertEqual(self.run_counts(), 0)
        self.write(ac.sample_glb()[:-4])
        self.assertEqual(self.run_counts(), 1)

    def test_glb_without_expectations_fails(self):
        (self.bench / "bench.glb").write_bytes(ac.sample_glb())
        self.assertEqual(self.run_counts(), 1)

    def test_missing_node_and_old_node_are_unavailable(self):
        with mock.patch.object(ac.shutil, "which", return_value=None):
            self.assertEqual(ac.main(["validator"], root=self.tmp), ac.SKIP)
        with mock.patch.object(ac, "MIN_NODE", (999, 0, 0)), \
             mock.patch.object(ac.shutil, "which", return_value=sys.executable):
            with self.assertRaisesRegex(ac.Unavailable, "need >= 999.0.0"):
                ac.node_executable()

    def module(self, path):
        env = {**os.environ, "PATH": path}
        done = subprocess.run([sys.executable, str(ROOT / "scripts/ci/checks/28-assets.py")], env=env,
                              capture_output=True, encoding="utf-8", errors="replace", check=False)
        return done.returncode, done.stdout + done.stderr

    def test_module_without_node_skips_and_names_the_reason(self):
        code, out = self.module(str(self.tmp))
        self.assertEqual(code, 77, out)
        self.assertIn("SKIP  Khronos validator not run: node is not installed", out)

    @unittest.skipUnless(shutil.which("node"), "node is not installed")
    def test_validator_report_decides_v1(self):
        package = self.tmp / "node_modules" / "gltf-validator"
        package.mkdir(parents=True)
        (package / "index.js").write_text(FAKE_VALIDATOR, encoding="utf-8")
        self.write(ac.sample_glb())
        with mock.patch.dict(os.environ, {"NODE_PATH": str(package.parent)}):
            self.assertEqual(ac.main(["validator"], root=self.tmp / "assets"), 0)
            self.write(ac.sample_glb()[:-4])
            self.assertEqual(ac.main(["validator"], root=self.tmp / "assets"), 1)


if __name__ == "__main__":
    unittest.main()
