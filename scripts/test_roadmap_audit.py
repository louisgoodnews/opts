#!/usr/bin/env python3
"""Tests of the H01 rule of `roadmap_audit.py` (ISS-025): a checked board line must cite a commit
hash that git resolves. Run: python3 scripts/test_roadmap_audit.py"""
import subprocess
import sys
import tempfile
import unittest
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import roadmap_audit as r  # noqa: E402
import roadmap_hash_ratchet as ratchet  # noqa: E402


def head_hash() -> str:
    return subprocess.run(["git", "rev-parse", "--short=10", "HEAD"], cwd=r.ROOT,
                          capture_output=True, text=True, check=True).stdout.strip()


class Slug(unittest.TestCase):
    def test_bold_title_becomes_a_dashed_id(self):
        line = "- [x] 🟠 **Batch 4: Source files to the 150-line rule** (M-0151) — done"
        self.assertEqual(r.slug(line), "batch-4-source-files-to-the-150-line-rule")

    def test_line_without_bold_title_uses_its_start(self):
        self.assertEqual(r.slug("- [x] plain text, no title"), "plain-text-no-title")


class UnhashedBoardLines(unittest.TestCase):
    def test_a_resolved_hash_passes_a_missing_one_fails(self):
        lines = [
            f"- [x] **Done item** — done 2026-11-22, commit `{head_hash()}`.",
            "- [x] **Done without hash** — done 2026-11-22 on agent/x.",
            "- [ ] **Open item** — no hash needed.",
        ]
        found = r.unhashed_board_lines(lines)
        self.assertEqual([key for key, _ in found], ["done-without-hash"])

    def test_an_invented_hash_fails(self):
        lines = ["- [x] **Invented** — commit `0123456789abcdef0123456789abcdef01234567`."]
        self.assertEqual(len(r.unhashed_board_lines(lines)), 1)

    def test_a_hash_of_a_tree_or_blob_is_not_a_commit(self):
        tree = subprocess.run(["git", "rev-parse", "--short=10", "HEAD^{tree}"], cwd=r.ROOT,
                              capture_output=True, text=True, check=True).stdout.strip()
        lines = [f"- [x] **Tree** — hash `{tree}`."]
        self.assertEqual(len(r.unhashed_board_lines(lines)), 1)


ROADMAP_LINE = "- [x] **Roadmap item** — done 2026-11-22 on agent/x."


class RoadmapRatchet(unittest.TestCase):
    """ISS-129 step 1 (decision 0032): a new unhashed roadmap `- [x] ` line fails, a baselined one
    passes, a baselined line that now resolves a hash must leave the baseline."""

    def test_a_new_unhashed_line_is_new(self):
        now = ratchet.unhashed([("ROADMAP.md", ROADMAP_LINE)], r.ROOT)
        new, stale = ratchet.compare(now, Counter())
        self.assertEqual(new, [("ROADMAP.md", ROADMAP_LINE)])
        self.assertEqual(stale, [])

    def test_a_baselined_unhashed_line_passes(self):
        key = ("ROADMAP.md", ROADMAP_LINE)
        now = ratchet.unhashed([key], r.ROOT)
        new, stale = ratchet.compare(now, Counter([key]))
        self.assertEqual((new, stale), ([], []))

    def test_a_baselined_line_that_now_has_a_hash_is_stale(self):
        key = ("docs/src/roadmap/phase-1/M-0001.md", f"- [x] **Hashed now** — commit `{head_hash()}`.")
        now = ratchet.unhashed([key], r.ROOT)
        self.assertEqual(now, [])
        new, stale = ratchet.compare(now, Counter([key]))
        self.assertEqual((new, stale), ([], [key]))

    def test_a_hash_that_does_not_resolve_counts_as_unhashed(self):
        line = "- [x] **Invented** — commit `0123456789abcdef0123456789abcdef01234567`."
        self.assertEqual(len(ratchet.unhashed([("ROADMAP.md", line)], r.ROOT)), 1)

    def test_a_resolving_hash_passes(self):
        line = f"- [x] **Hashed** — commit `{head_hash()}`."
        self.assertEqual(ratchet.unhashed([("ROADMAP.md", line)], r.ROOT), [])

    def test_a_second_copy_of_a_baselined_line_is_new(self):
        key = ("ROADMAP.md", ROADMAP_LINE)
        now = ratchet.unhashed([key, key], r.ROOT)
        new, stale = ratchet.compare(now, Counter([key]))
        self.assertEqual((new, stale), ([key], []))

    def test_write_shrinks_the_baseline_and_refuses_new_lines(self):
        keep = ("ROADMAP.md", ROADMAP_LINE)
        drop = ("ROADMAP.md", "- [x] **Gone** — done.")
        with tempfile.TemporaryDirectory(dir=scratch_dir()) as tmp:
            root = Path(tmp)
            (root / "docs/dev").mkdir(parents=True)
            (root / "ROADMAP.md").write_text(ROADMAP_LINE + "\n" + "- [x] **Fresh** — done.\n")
            (root / "docs/src/roadmap").mkdir(parents=True)
            base = root / ratchet.BASELINE
            base.write_text(f"# header\n{keep[0]}\t{keep[1]}\n{drop[0]}\t{drop[1]}\n")
            written, refused = ratchet.write_baseline(root)
            self.assertEqual((written, refused), (1, 1))
            self.assertEqual(ratchet.read_baseline(base), Counter([keep]))

    def test_the_committed_baseline_is_in_step_with_the_tree(self):
        now = ratchet.unhashed(ratchet.checked_lines(r.ROOT), r.ROOT)
        new, stale = ratchet.compare(now, ratchet.read_baseline(r.ROOT / ratchet.BASELINE))
        self.assertEqual((new, stale), ([], []))


def scratch_dir() -> str:
    """Scratch parent for temporary test trees (the machine's `/tmp` is not used)."""
    path = Path("/home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/work")
    path.mkdir(parents=True, exist_ok=True)
    return str(path)


if __name__ == "__main__":
    unittest.main()
