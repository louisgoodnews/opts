#!/usr/bin/env python3
"""Unit tests for scripts/install_counts.py (stdlib unittest; run with python3 -m unittest or directly)."""
import os
import sys
import tempfile
import unittest
from pathlib import Path

# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import install_counts as ic  # noqa: E402


class DecodeTests(unittest.TestCase):
    def test_utf16_bom(self):
        raw = "[map]\r\n1\r\n2\r\nfile.map\r\n".encode("utf-16")
        self.assertIn("[map]", ic.decode_cfg(raw))

    def test_utf16_le_without_bom(self):
        raw = "[map]\r\n".encode("utf-16-le")
        self.assertIn("[map]", ic.decode_cfg(raw))

    def test_utf8_bom_and_cp1252(self):
        self.assertEqual(ic.decode_cfg("﻿abc".encode("utf-8")), "abc")
        self.assertEqual(ic.decode_cfg("Städte".encode("cp1252")), "Städte")


class MapEntryTests(unittest.TestCase):
    def test_three_value_records_in_order(self):
        text = "[name]\nX\n\n[map]\n1093\n10760\ntile_1093_10760.map\n\n[map]\n1094\n10760\ntile_1094_10760.map\n"
        self.assertEqual(ic.map_entries(text), [
            ("1093", "10760", "tile_1093_10760.map"),
            ("1094", "10760", "tile_1094_10760.map"),
        ])

    def test_header_case_and_short_record(self):
        text = "[MAP]\n5\n6\n[map]\n7\n"
        self.assertEqual(ic.map_entries(text), [("5", "6", None), ("7", None, None)])

    def test_no_entries(self):
        self.assertEqual(ic.map_entries("[name]\nX\n"), [])


class SuffixTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        root = self.tmp.name
        for rel in ["a.bus", "B.BUS", "sub/c.bus", "d.o3d.hole", "e.hole", "f.map.prt", "g.prt", "h.PRT"]:
            path = os.path.join(root, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "wb").close()
        self.root = root

    def tearDown(self):
        self.tmp.cleanup()

    def test_case_split(self):
        got = ic.count_suffixes(self.root, [".bus"])
        self.assertEqual(got[".bus"], (3, 2, 1))  # all, exact lower case, upper-case only

    def test_compound_suffix_and_plain_suffix(self):
        got = ic.count_suffixes(self.root, [".hole", ".o3d.hole", ".map.prt", ".prt"])
        self.assertEqual(got[".hole"][0], 2)      # e.hole and d.o3d.hole both end in .hole
        self.assertEqual(got[".o3d.hole"][0], 1)
        self.assertEqual(got[".map.prt"][0], 1)
        self.assertEqual(got[".prt"], (3, 2, 1))  # f.map.prt and g.prt (exact), h.PRT (upper)


class TileTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        maps = os.path.join(self.tmp.name, "maps", "Town")
        os.makedirs(maps)
        with open(os.path.join(maps, "global.cfg"), "wb") as fh:
            fh.write("[map]\r\n1\r\n2\r\ntile_1_2.map\r\n[map]\r\n3\r\n4\r\ntile_3_4.map\r\n".encode("utf-16"))
        open(os.path.join(maps, "TILE_1_2.MAP"), "wb").close()  # listed in other case: present
        open(os.path.join(maps, "tile_9_9.map"), "wb").close()  # on disk, not listed
        open(os.path.join(maps, "tile_1_2.map.prt"), "wb").close()
        with open(os.path.join(maps, "route.ttp"), "wb") as fh:
            fh.write("see tile_3_4.map".encode("utf-16"))  # names a listed tile outside global.cfg
        self.root = self.tmp.name

    def tearDown(self):
        self.tmp.cleanup()

    def test_listed_present_missing_and_on_disk(self):
        rows = ic.tile_counts(self.root)
        self.assertEqual(len(rows), 1)
        r = rows[0]
        self.assertEqual((r["listed"], r["present"], r["missing"]), (2, 1, 1))
        self.assertEqual(r["on_disk"], 2)  # TILE_1_2.MAP and tile_9_9.map; the .prt is not a tile
        self.assertEqual(r["missing_referenced"], 1)  # tile_3_4.map is missing and named in route.ttp


if __name__ == "__main__":
    unittest.main()
