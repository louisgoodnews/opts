#!/usr/bin/env python3
"""Unit tests for the spec check in sdk/kits/bench.py (OPTS-208, step 1). No Blender needed.
Run: python3 scripts/test_bench_spec.py"""
import copy
import json
import sys
import tempfile
import unittest
from pathlib import Path

# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "sdk" / "kits"))
import bench  # noqa: E402

VALID = {"type": "scenery.bench", "length_m": 2.0, "depth_m": 0.5, "seat_height_m": 0.45,
         "slats": 6, "material": "wood_placeholder"}


class CheckSpecTests(unittest.TestCase):
    def test_example_spec_is_valid(self):
        self.assertEqual(bench.check_spec(copy.deepcopy(VALID)), [])

    def test_non_object_is_rejected(self):
        self.assertEqual(bench.check_spec([1, 2]), ["spec must be a JSON object"])

    def test_missing_and_unknown_keys_are_named(self):
        spec = copy.deepcopy(VALID)
        del spec["slats"]
        spec["colour"] = "red"
        problems = bench.check_spec(spec)
        self.assertIn("missing keys: slats", problems)
        self.assertIn("unknown keys: colour", problems)

    def test_wrong_type_is_named(self):
        spec = dict(VALID, type="scenery.shelter")
        self.assertIn('type must be "scenery.bench"', bench.check_spec(spec))

    def test_metre_values_outside_range_are_named(self):
        spec = dict(VALID, length_m=100.0)
        self.assertEqual(bench.check_spec(spec), ["length_m = 100.0 is outside 0.5..10.0"])

    def test_non_finite_and_bool_metres_are_rejected(self):
        for bad in (float("nan"), float("inf"), True, "2.0"):
            with self.subTest(value=bad):
                problems = bench.check_spec(dict(VALID, depth_m=bad))
                self.assertEqual(problems, ["depth_m must be a finite number"])

    def test_slats_must_be_integer_in_range(self):
        self.assertEqual(bench.check_spec(dict(VALID, slats=2.5)), ["slats must be an integer"])
        self.assertEqual(bench.check_spec(dict(VALID, slats=True)), ["slats must be an integer"])
        self.assertEqual(bench.check_spec(dict(VALID, slats=0)), ["slats = 0 is outside 1..50"])

    def test_material_must_be_identifier(self):
        for bad in ("Wood", "", "wood-placeholder", 7):
            with self.subTest(material=bad):
                problems = bench.check_spec(dict(VALID, material=bad))
                self.assertEqual(problems, ["material must be a lower-case identifier (a-z, 0-9, _)"])

    def test_material_with_control_character_is_rejected(self):
        for bad in ("wood\n", "wood\r\n", "\nwood", "wo\nod", "wood\t", "wood\0"):
            with self.subTest(material=bad):
                problems = bench.check_spec(dict(VALID, material=bad))
                self.assertEqual(problems, ["material must be a lower-case identifier (a-z, 0-9, _)"])

    def test_huge_integers_are_spec_errors(self):
        for huge in (10 ** 400, -(10 ** 400), 10 ** 5000):
            for name, bounds in (("length_m", "0.5..10.0"), ("slats", "1..50")):
                with self.subTest(key=name, bits=huge.bit_length()):
                    problems = bench.check_spec(dict(VALID, **{name: huge}))
                    self.assertEqual(
                        problems, [f"{name} = (a very large integer) is outside {bounds}"])

    def test_all_problems_are_collected(self):
        spec = dict(VALID, length_m=0.1, slats=99, material="X")
        self.assertEqual(len(bench.check_spec(spec)), 3)


class MainTests(unittest.TestCase):
    def _write(self, folder, data):
        path = Path(folder) / "spec.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return str(path)

    def test_valid_file_exits_zero(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as folder:
            self.assertEqual(bench.main(["--spec", self._write(folder, VALID)]), 0)

    def test_invalid_file_exits_one(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as folder:
            self.assertEqual(bench.main(["--spec", self._write(folder, dict(VALID, slats=0))]), 1)

    def test_huge_integer_file_exits_one(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as folder:
            path = self._write(folder, dict(VALID, depth_m=10 ** 400))
            self.assertEqual(bench.main(["--spec", path]), 1)

    def test_unreadable_file_exits_two(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as folder:
            self.assertEqual(bench.main(["--spec", str(Path(folder) / "missing.json")]), 2)
            broken = Path(folder) / "broken.json"
            broken.write_text("{", encoding="utf-8")
            self.assertEqual(bench.main(["--spec", str(broken)]), 2)

    def test_missing_argument_exits_two(self):
        self.assertEqual(bench.main([]), 2)
        self.assertEqual(bench.main(["--spec"]), 2)


if __name__ == "__main__":
    unittest.main()
