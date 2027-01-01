#!/usr/bin/env python3
"""Unit tests for the bench .glb reader and the V2/V3 checks (OPTS-208, step 2). No Blender needed.
Run: python3 scripts/test_bench_glb.py"""
import hashlib
import json
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bench_testkit as kit  # noqa: E402
import bench_geom  # noqa: E402
import bench_glb  # noqa: E402
import bench_verify  # noqa: E402

SPEC = kit.SPEC


class GlbReaderTests(unittest.TestCase):
    def test_valid_container_is_parsed(self):
        doc = kit.document(SPEC)
        self.assertEqual(bench_glb.parse_glb(kit.glb_bytes(doc)), doc)

    def test_bad_containers_are_refused(self):
        good = kit.glb_bytes({"asset": {"version": "2.0"}})
        cases = {
            "magic": b"glTX" + good[4:],
            "version": good[:4] + struct.pack("<I", 3) + good[8:],
            "length": good[:8] + struct.pack("<I", 99) + good[12:],
            "short": good[:10],
            "chunk type": good[:16] + struct.pack("<I", 0) + good[20:],
            "bad json": kit.glb_bytes(None, body_override=b"{not json"),
            "json not object": kit.glb_bytes(None, body_override=b"[1, 2]"),
        }
        for name, data in cases.items():
            with self.subTest(name), self.assertRaises(bench_glb.GlbError):
                bench_glb.parse_glb(data)

    def test_counts_and_bounds_come_from_the_document(self):
        doc = kit.document(SPEC)
        self.assertEqual(bench_glb.counts(doc), {"vertices": 192, "triangles": 96, "material_slots": 1})
        self.assertEqual(bench_glb.bounds(doc), ([-1.0, 0.0, -0.25], [1.0, 0.45, 0.25]))

    def test_missing_position_is_refused(self):
        doc = kit.document(SPEC)
        doc["meshes"][0]["primitives"][0]["attributes"] = {}
        with self.assertRaises(bench_glb.GlbError):
            bench_glb.counts(doc)


class VerifyTests(unittest.TestCase):
    def test_matching_document_has_no_problems(self):
        self.assertEqual(bench_verify.verify_document(kit.document(SPEC), bench_geom.expected(SPEC)), [])

    def test_count_mismatch_names_the_rule(self):
        found = {"vertices": 1, "triangles": 96, "material_slots": 1}
        self.assertEqual(bench_verify.check_counts(found, bench_geom.expected(SPEC)),
                         ["V2 counts: vertices is 1, expected 192"])

    def test_hundredfold_scale_fails_the_footprint_check(self):
        doc = kit.document(SPEC)
        doc["accessors"][0]["min"] = [-100.0, 0.0, -25.0]
        doc["accessors"][0]["max"] = [100.0, 45.0, 25.0]
        problems = bench_verify.verify_document(doc, bench_geom.expected(SPEC))
        self.assertTrue(any(p.startswith("V3 units: x span") for p in problems), problems)

    def test_raised_pivot_fails_the_pivot_check(self):
        problems = bench_verify.check_bounds([-1, 0.5, -0.25], [1, 0.45, 0.25], bench_geom.expected(SPEC))
        self.assertEqual(len(problems), 1)
        self.assertTrue(problems[0].startswith("V3 pivot"))

    def test_sha256_matches_hashlib(self):
        folder = Path(tempfile.mkdtemp(dir=kit.SCRATCH))
        target = folder / "bytes.bin"
        target.write_bytes(b"bench" * 1000)
        self.assertEqual(bench_verify.sha256_file(target), hashlib.sha256(b"bench" * 1000).hexdigest())


if __name__ == "__main__":
    unittest.main()
