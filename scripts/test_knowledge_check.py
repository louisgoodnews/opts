#!/usr/bin/env python3
"""Unit tests for scripts/knowledge_check.py, run against temporary hubs (stdlib unittest only).

Run: python3 scripts/test_knowledge_check.py
The temporary directories live under ~/.local/share/opts/benchmark/test-scratch (never the system temp dir).
"""
import io
import os
import contextlib
import sys
import tempfile
import unittest
from pathlib import Path

# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import knowledge_check as kc  # noqa: E402

SPEC = "# Spec\n\n## Section One\n\nBody.\n"

GLOSSARY = """# Glossary: test

## Index

### Good term

| Field | Value |
| :--- | :--- |
| **Evidence** | [C] |
| **Spec** | [spec](../../src/spec.md#section-one) |

### Untagged term

Defined in [spec](../../src/spec.md#section-one) with no evidence tag.
"""

HUB_README = """# Hub

- [glossary](glossary/terms.md)
- [good anchor](glossary/terms.md#good-term)
- [broken file](glossary/missing.md)
- [missing anchor](glossary/terms.md#no-such-heading)
"""


def make_hub(root, files):
    for rel, text in files.items():
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(text)


def fixture(root):
    make_hub(root, {
        "docs/src/spec.md": SPEC,
        "docs/knowledge/README.md": HUB_README,
        "docs/knowledge/glossary/terms.md": GLOSSARY,
    })


def clean_hub(root):
    make_hub(root, {
        "docs/src/spec.md": SPEC,
        "docs/knowledge/README.md": "[g](glossary/terms.md)\n",
        "docs/knowledge/glossary/terms.md": GLOSSARY.replace(
            "### Untagged term\n\nDefined in [spec](../../src/spec.md#section-one) with no evidence tag.\n", ""
        ),
    })


class LinkAndGlossaryTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.root = self._tmp.name
        fixture(self.root)
        self.findings = kc.check_links(self.root) + kc.check_glossary(self.root)

    def tearDown(self):
        self._tmp.cleanup()

    def test_one_finding_per_defect(self):
        self.assertEqual(len(self.findings), 3, self.findings)

    def test_untagged_entry_is_reported(self):
        hits = [f for f in self.findings if f.startswith("source:")]
        self.assertEqual(len(hits), 1)
        self.assertIn("'Untagged term' has no evidence tag", hits[0])

    def test_good_entry_is_not_reported(self):
        self.assertFalse(any("Good term" in f for f in self.findings))

    def test_broken_link_is_reported(self):
        hits = [f for f in self.findings if f.startswith("link:")]
        self.assertEqual(len(hits), 1)
        self.assertIn("glossary/missing.md", hits[0])
        self.assertIn("README.md:", hits[0])

    def test_missing_anchor_is_reported(self):
        hits = [f for f in self.findings if f.startswith("anchor:")]
        self.assertEqual(len(hits), 1)
        self.assertIn("#no-such-heading", hits[0])

    def test_existing_anchor_is_accepted(self):
        self.assertIn("good-term", kc.anchors(os.path.join(self.root, "docs/knowledge/glossary/terms.md")))
        self.assertIn("section-one", kc.anchors(os.path.join(self.root, "docs/src/spec.md")))

    def test_clean_hub_has_no_findings(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            clean_hub(tmp)
            self.assertEqual(kc.check_links(tmp) + kc.check_glossary(tmp), [])

    def test_main_exit_codes(self):
        out = io.StringIO()
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp, contextlib.redirect_stdout(out):
            clean_hub(tmp)
            self.assertEqual(kc.main(["--check"], root=tmp), 0)
        with contextlib.redirect_stdout(out):
            self.assertEqual(kc.main(["--check"], root=self.root), 1)


class CensusTests(unittest.TestCase):
    """Census re-run against a fake install and a fake report 01 (counts only)."""

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.root = os.path.join(self._tmp.name, "hub")
        self.install = os.path.join(self._tmp.name, "install")
        # 3 files, keys {txt, bus, (no extension)}: 3 files, 3 keys.
        make_hub(self.install, {"a.txt": "x", "sub/b.BUS": "x", "sub/README": "x"})
        os.makedirs(os.path.join(self.install, "emptydir"), exist_ok=True)

    def tearDown(self):
        self._tmp.cleanup()

    def report(self, files, keys):
        make_hub(self.root, {
            "docs/knowledge/reports/01-installation-inventory.md":
                f"Totals: **{files} files, 1 bytes (0 GiB)**.\n\nResult: **{keys} keys** (x).\n",
        })

    def test_matching_counts_are_clean(self):
        self.report("3", "3")
        self.assertEqual(kc.check_census(self.root, self.install), ([], None))

    def test_mismatched_counts_give_one_finding_each(self):
        self.report("4,000", "5")
        findings, note = kc.check_census(self.root, self.install)
        self.assertIsNone(note)
        self.assertEqual(len(findings), 2, findings)
        self.assertIn("files on install 3, report 01 states 4000", findings[0])
        self.assertIn("extension keys on install 3, report 01 states 5", findings[1])

    def test_absent_install_is_a_note_not_a_finding(self):
        self.report("3", "3")
        findings, note = kc.check_census(self.root, os.path.join(self._tmp.name, "nope"))
        self.assertEqual(findings, [])
        self.assertIn("skipped", note)

    def test_no_install_argument_is_a_note(self):
        self.report("3", "3")
        findings, note = kc.check_census(self.root, None)
        self.assertEqual(findings, [])
        self.assertIn("no --install", note)

    def test_census_counts_regular_files_and_keys(self):
        self.assertEqual(kc.census(self.install)[:2], (3, 3))


if __name__ == "__main__":
    unittest.main()
