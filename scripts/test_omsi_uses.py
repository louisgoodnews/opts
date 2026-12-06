#!/usr/bin/env python3
"""Tests of `omsi_uses.py` (M-0177): the ratchet count must not depend on where the repository
lives. The pre-commit hook exports the staged tree to `target/precommit-tree`; a `target` component
in the absolute path used to skip every file, so the count read 0 and the check passed vacuously.
Only the part of the path below the repository root decides whether a file is skipped.
Run: python3 scripts/test_omsi_uses.py"""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import omsi_uses as ou  # noqa: E402


class CountsUnderTargetDir(unittest.TestCase):
    def test_repo_inside_a_target_directory_is_still_counted(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "target" / "precommit-tree"
            src = root / "crates" / "opts-bevy" / "src"
            src.mkdir(parents=True)
            (src / "a.rs").write_text("use opts_core::formats::bus::BusManifest;\n", encoding="utf-8")
            saved = ou.ROOT
            ou.ROOT = root
            try:
                self.assertEqual(ou.counts()["opts-bevy"], 1)
            finally:
                ou.ROOT = saved

    def test_target_directory_inside_the_repo_is_skipped(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "repo"
            build = root / "crates" / "opts-bevy" / "target"
            build.mkdir(parents=True)
            (build / "gen.rs").write_text("use opts_omsi::x;\n", encoding="utf-8")
            saved = ou.ROOT
            ou.ROOT = root
            try:
                self.assertEqual(ou.counts()["opts-bevy"], 0)
            finally:
                ou.ROOT = saved


if __name__ == "__main__":
    unittest.main()
