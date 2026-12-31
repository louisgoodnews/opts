#!/usr/bin/env python3
"""Tests for sdk/asset_validate.py and the hash log of sdk/job_folder.py (no Blender needed)."""
import hashlib
import json
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path

_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "sdk"))

import asset_validate as av  # noqa: E402
import job_folder as jf  # noqa: E402


def make_glb(chunk_type=b"JSON", version=2, length=None):
    """Return the bytes of a minimal GLB: header, one 4-byte chunk of ``chunk_type``."""
    chunk = struct.pack("<I4s", 4, chunk_type) + b"{}  "
    total = 12 + len(chunk) if length is None else length
    return struct.pack("<4sII", b"glTF", version, total) + chunk


@unittest.skipIf(os.name == "nt", "symlink and fake-file checks are POSIX")
class AssetValidateTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)

    def write(self, name, data):
        path = self.folder / name
        path.write_bytes(data)
        return path

    def test_valid_glb_passes(self):
        record = av.validate(self.write("ok.glb", make_glb()), "glb")
        self.assertTrue(record["ok"])
        self.assertEqual(record["errors"], [])

    def test_wrong_magic_is_reported(self):
        data = b"XXXX" + make_glb()[4:]
        self.assertIn("missing glTF magic", av.validate(self.write("m.glb", data), "glb")["errors"])

    def test_wrong_version_is_reported(self):
        errors = av.validate(self.write("v.glb", make_glb(version=1)), "glb")["errors"]
        self.assertIn("glTF version 1 is not 2", errors)

    def test_declared_length_must_match_file_size(self):
        errors = av.validate(self.write("l.glb", make_glb(length=99)), "glb")["errors"]
        self.assertTrue(any("differs from file size" in text for text in errors), errors)

    def test_first_chunk_must_be_json(self):
        errors = av.validate(self.write("c.glb", make_glb(chunk_type=b"BIN\0")), "glb")["errors"]
        self.assertIn("first chunk is not JSON", errors)

    def test_truncated_file_is_reported(self):
        errors = av.validate(self.write("t.glb", b"glTF\x02"), "glb")["errors"]
        self.assertIn("file is shorter than the glTF header and first chunk head", errors)

    def test_empty_and_missing_files_are_reported(self):
        empty = self.write("e.glb", b"")
        self.assertEqual(av.validate(empty, "glb")["errors"], ["file is empty"])
        missing = av.validate(self.folder / "none.glb", "glb")
        self.assertEqual(missing["errors"], ["no regular file at this path"])

    def test_symlink_is_refused(self):
        link = self.folder / "link.glb"
        os.symlink(self.write("real.glb", make_glb()), link)
        self.assertEqual(av.validate(link, "glb")["errors"], ["symlinks are refused"])

    def test_unknown_content_type_raises(self):
        with self.assertRaises(ValueError):
            av.validate(self.write("x.obj", b"v 0"), "obj")

    def test_job_log_gets_hash_of_validated_file(self):
        data = make_glb()
        job = jf.new_job(self.folder / "jobs")
        record = av.validate(self.write("ok.glb", data), "glb", job)
        self.assertEqual(record["sha256"], hashlib.sha256(data).hexdigest())
        entry = json.loads((job / jf.LOG_NAME).read_text(encoding="utf-8").splitlines()[-1])
        self.assertEqual(entry["role"], "validated")
        self.assertTrue(entry["ok"])
        self.assertEqual(entry["sha256"], record["sha256"])

    def test_failed_file_is_still_logged_with_ok_false(self):
        job = jf.new_job(self.folder / "jobs")
        av.validate(self.write("bad.glb", b"nope nope nope nope"), "glb", job)
        entry = json.loads((job / jf.LOG_NAME).read_text(encoding="utf-8").splitlines()[-1])
        self.assertFalse(entry["ok"])

    def test_cli_exit_codes(self):
        good = self.write("cli.glb", make_glb())
        bad = self.write("cli-bad.glb", b"nope")
        self.assertEqual(av.main([str(good), "--type", "glb"]), 0)
        self.assertEqual(av.main([str(bad), "--type", "glb"]), 1)


if __name__ == "__main__":
    unittest.main()
