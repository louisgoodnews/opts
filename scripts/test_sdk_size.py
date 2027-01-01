#!/usr/bin/env python3
"""Unit tests for scripts/sdk_size_check.py (OPTS-212). Temporary folders are made under the
benchmark scratch area in HOME, never the system temp dir. Run: python3 scripts/test_sdk_size.py"""
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(ROOT / "scripts"))
import sdk_size_check as sc  # noqa: E402


def _index(topics: list[str]) -> str:
    entries = [{"id": Path(t).stem, "file": f"topics/{t}"} for t in topics]
    return json.dumps({"version": 1, "always_loaded": ["primer.md", "index.json"], "topics": entries})


class SdkSizeTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.sdk = Path(self.tmp.name) / "sdk"
        (self.sdk / "topics").mkdir(parents=True)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def _write(self, rel: str, size: int) -> None:
        (self.sdk / rel).write_bytes(b"x" * size)

    def _good(self) -> None:
        self._write("primer.md", 1000)
        self._write("topics/a.md", 500)
        (self.sdk / "index.json").write_text(_index(["a.md"]), encoding="utf-8")

    def test_good_folder_passes(self) -> None:
        self._good()
        problems, sizes = sc.check(self.sdk)
        self.assertEqual(problems, [])
        self.assertEqual(sizes["topics"], {"a.md": 500})

    def test_payload_at_limit_passes_and_one_over_fails(self) -> None:
        self._good()
        index_size = (self.sdk / "index.json").stat().st_size
        self._write("primer.md", sc.ALWAYS_LOADED_LIMIT - index_size)
        self.assertEqual(sc.check(self.sdk)[0], [])
        self._write("primer.md", sc.ALWAYS_LOADED_LIMIT - index_size + 1)
        problems, _ = sc.check(self.sdk)
        self.assertTrue(any(p.startswith("SIZE-A") for p in problems), problems)

    def test_topic_at_limit_passes_and_one_over_fails(self) -> None:
        self._good()
        self._write("topics/a.md", sc.TOPIC_LIMIT)
        self.assertEqual(sc.check(self.sdk)[0], [])
        self._write("topics/a.md", sc.TOPIC_LIMIT + 1)
        problems, _ = sc.check(self.sdk)
        self.assertEqual(len(problems), 1)
        self.assertIn("SIZE-T: topics/a.md", problems[0])

    def test_unlisted_topic_fails(self) -> None:
        self._good()
        self._write("topics/b.md", 10)
        problems, _ = sc.check(self.sdk)
        self.assertEqual(problems, ["IDX: topics/b.md is not named in index.json"])

    def test_missing_indexed_file_fails(self) -> None:
        self._good()
        (self.sdk / "topics/a.md").unlink()
        problems, _ = sc.check(self.sdk)
        self.assertTrue(any("does not exist" in p for p in problems), problems)

    def test_broken_index_is_reported_not_raised(self) -> None:
        self._good()
        (self.sdk / "index.json").write_text("{not json", encoding="utf-8")
        problems, _ = sc.check(self.sdk)
        self.assertTrue(any("cannot be read as JSON" in p for p in problems), problems)

    def test_main_exit_codes(self) -> None:
        self._good()
        self.assertEqual(sc.main(["--sdk", str(self.sdk)]), 0)
        self._write("topics/a.md", sc.TOPIC_LIMIT + 1)
        self.assertEqual(sc.main(["--sdk", str(self.sdk)]), 1)

    def test_repository_sdk_passes(self) -> None:
        self.assertEqual(sc.main(["--sdk", str(ROOT / "sdk")]), 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
