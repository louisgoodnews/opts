#!/usr/bin/env python3
"""Unit tests for the bench export geometry and CLI (OPTS-208, step 2). No Blender needed.
The bpy module is never imported here. Run: python3 scripts/test_bench_export.py"""
import copy
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bench_testkit as kit  # noqa: E402  (also puts sdk/kits on sys.path)
import bench  # noqa: E402
import bench_geom  # noqa: E402

SPEC = kit.SPEC


class GeometryTests(unittest.TestCase):
    def test_every_box_face_points_outward(self):
        corners = bench_geom.box_vertices((-1, 0, -2), (3, 4, 5))
        for quad in bench_geom.box_faces():
            self.assertTrue(kit.outward(quad, corners, (1, 2, 1.5)), quad)

    def test_parts_are_legs_and_slats_inside_the_footprint(self):
        parts = bench_geom.parts(SPEC)
        self.assertEqual(len(parts), 2 + SPEC["slats"])
        self.assertEqual(parts[0][0], "leg_left")
        self.assertEqual(parts[-1][0], "slat_06")
        for _, lo, hi in parts:
            self.assertLessEqual(-1.0, lo[0])
            self.assertLessEqual(hi[0], 1.0)
            self.assertLessEqual(-0.25, lo[2])
            self.assertLessEqual(hi[2], 0.25)
            self.assertLess(lo[1], hi[1])

    def test_expected_values(self):
        expected = bench_geom.expected(SPEC)
        self.assertEqual(expected["vertices"], 8 * 24)
        self.assertEqual(expected["triangles"], 8 * 12)
        self.assertEqual(expected["material_slots"], 1)
        self.assertEqual(expected["min"], [-1.0, 0.0, -0.25])
        self.assertEqual(expected["max"], [1.0, 0.45, 0.25])
        self.assertEqual(expected["half_extents"], [1.0, 0.225, 0.25])

    def test_object_names_are_stable(self):
        names = bench_geom.object_names(SPEC)
        self.assertEqual(names[:2], ["bench_leg_left", "bench_leg_right"])
        self.assertEqual(names[2], "bench_slat_01")

    def test_blender_axes_are_a_rotation_that_keeps_outward_faces(self):
        corners = bench_geom.box_vertices((-1, 0, -2), (3, 4, 5))
        mapped = bench_geom.to_blender_axes(corners)
        self.assertEqual(mapped[0], (-1, 2, 0))
        for quad in bench_geom.box_faces():
            self.assertTrue(kit.outward(quad, mapped, (1, -1.5, 2)), quad)


class CliExportTests(unittest.TestCase):
    def _spec_file(self, spec):
        folder = Path(tempfile.mkdtemp(dir=kit.SCRATCH))
        path = folder / "spec.json"
        path.write_text(json.dumps(spec), encoding="utf-8")
        return str(path)

    def test_blender_style_arguments_are_read_after_the_separator(self):
        path = self._spec_file(copy.deepcopy(SPEC))
        self.assertEqual(bench.main(["-b", "--factory-startup", "--python", "x.py", "--", "--spec", path]), 0)

    def test_invalid_spec_still_exits_1_before_any_export(self):
        path = self._spec_file(dict(SPEC, slats=0))
        self.assertEqual(bench.main(["--spec", path, "--out", "unused.glb"]), 1)

    def test_out_without_path_is_usage_error(self):
        path = self._spec_file(copy.deepcopy(SPEC))
        self.assertEqual(bench.main(["--spec", path, "--out"]), 2)

    def test_export_without_bpy_exits_3(self):
        try:
            import bpy  # noqa: F401
            self.skipTest("bpy is importable here; the export would run")
        except ImportError:
            pass
        path = self._spec_file(copy.deepcopy(SPEC))
        self.assertEqual(bench.main(["--spec", path, "--out", str(Path(path).parent / "bench.glb")]), 3)


if __name__ == "__main__":
    unittest.main()
