#!/usr/bin/env python3
"""Unit tests for scripts/knowledge_check.py and scripts/knowledge_check_fields.py, on temporary hubs
(stdlib unittest only).

Run: python3 scripts/test_knowledge_check.py
Temporary folders live under $KNOWLEDGE_CHECK_TEST_SCRATCH, or ~/.local/share/opts/benchmark/test-scratch
when that is unset. Never the system temp dir.
"""
import contextlib
import io
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

_SCRATCH = Path(os.environ.get("KNOWLEDGE_CHECK_TEST_SCRATCH")
                or Path.home() / ".local/share/opts/benchmark/test-scratch")
_SCRATCH.mkdir(parents=True, exist_ok=True)

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import knowledge_check as kc  # noqa: E402
import knowledge_check_fields as kf  # noqa: E402
from knowledge_common import read  # noqa: E402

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

# A complete strategy 5.1 entry; a test overrides a field with a value, or None to drop its row.
BASE_FIELDS = {
    "Kind": "OPTS concept", "Domain": "Engine and project", "Definition": "A test term.",
    "Spec": "[spec](../../src/spec.md#section-one)", "Report": "-",
    "Code home": "`crates/demo/src/lib.rs:1` (checked by read, 2026-11-27)",
    "Evidence": "[K]", "Status": "🟢 Specified", "Open": "-", "Aliases": "-",
    "Not to be confused with": "-", "Verified": "2026-11-27, spec and code, glossary editor", "Related": "-",
}


def make_hub(root, files):
    for rel, text in files.items():
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(text)


def entry(title, over=None):
    """One glossary entry in the strategy 5.1 table layout."""
    vals = {**BASE_FIELDS, **(over or {})}
    rows = "".join(f"| **{k}** | {v} |\n" for k, v in vals.items() if v is not None)
    return f"### {title}\n\n| Field | Value |\n| :--- | :--- |\n{rows}\n"


def project(root, *entries):
    """A hub with a spec page, a repository holding the Code home file, and a glossary of the entries."""
    make_hub(root, {
        "docs/src/spec.md": SPEC,
        "crates/demo/src/lib.rs": "fn main() {}\n",
        "Cargo.toml": "[workspace]\n",
        "docs/knowledge/glossary/terms.md": "# Glossary: test\n\n## Index\n\n" + "".join(entries),
    })


def fixture(root):
    make_hub(root, {
        "docs/src/spec.md": SPEC,
        "docs/knowledge/README.md": HUB_README,
        "docs/knowledge/glossary/terms.md": GLOSSARY,
    })


def clean_hub(root):
    project(root, entry("Good term"))
    make_hub(root, {"docs/knowledge/README.md": "[g](glossary/terms.md)\n"})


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

    def test_marked_quotation_is_exempt_only_in_audit_reports(self):
        row = "[old](gone.md) <!-- quoted -->\n"
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            make_hub(tmp, {"docs/knowledge/reports/03-audit.md": row,
                           "docs/knowledge/reports/04-other.md": row})
            hits = kc.check_links(tmp)
        self.assertEqual(len(hits), 1, hits)
        self.assertIn("04-other.md", hits[0])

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


class EntryChecksTests(unittest.TestCase):
    """Field, homonym, Code home and Spec anchor checks (knowledge_check_fields.py)."""

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.root = self._tmp.name

    def tearDown(self):
        self._tmp.cleanup()

    def findings(self, *entries):
        project(self.root, *entries)
        return kf.check_entries(self.root)

    def test_complete_entries_pass(self):
        out = self.findings(entry("Good term"), entry("Route", {"Not to be confused with": "`Lane` is the OPTS unit"}))
        self.assertEqual(out, [])

    def test_missing_field_is_reported(self):
        out = self.findings(entry("Term", {"Related": None}))
        self.assertEqual(len(out), 1, out)
        self.assertTrue(out[0].startswith("field:"))
        self.assertIn("lacks Related (strategy 5.1)", out[0])

    def test_entry_without_field_table_is_reported(self):
        out = self.findings("### Bullet term\n\n- **Spec page.** [spec](../../src/spec.md)\n\n")
        self.assertEqual(len(out), 1, out)
        self.assertIn("has no field table", out[0])

    def test_homonym_without_line_is_reported(self):
        out = self.findings(entry("Route", {"Not to be confused with": "-"}))
        self.assertEqual(len(out), 1, out)
        self.assertTrue(out[0].startswith("homonym:"))
        self.assertIn("homonym 'Route' (strategy 5.4)", out[0])

    def test_homonym_heading_with_parenthesis_is_matched(self):
        out = self.findings(entry("Event (Bevy)", {"Not to be confused with": None}))
        hits = [f for f in out if f.startswith("homonym:")]
        self.assertEqual(len(hits), 1, out)
        self.assertIn("homonym 'Event'", hits[0])

    def test_homonym_bullet_line_is_accepted(self):
        bullet = "### Trip\n\n- **Not to be confused with.** A run is one instance of a trip.\n\n"
        self.assertEqual([f for f in self.findings(bullet) if f.startswith("homonym:")], [])

    def test_non_homonym_needs_no_line(self):
        self.assertEqual(self.findings(entry("Asset", {"Not to be confused with": "-"})), [])

    def test_missing_code_home_path_is_reported(self):
        out = self.findings(entry("Term", {"Code home": "`crates/demo/src/gone.rs` (checked by ls, 2026-11-27)"}))
        self.assertEqual(len(out), 1, out)
        self.assertTrue(out[0].startswith("code-home:"))
        self.assertIn("Code home path `crates/demo/src/gone.rs` does not exist", out[0])

    def test_patterns_and_shorthand_are_not_checked(self):
        out = self.findings(entry("Term", {"Code home": "`crates/*/Cargo.toml`, `plugin.rs`, `derive(Bundle)`"}))
        self.assertEqual(out, [])

    def test_missing_spec_anchor_is_reported(self):
        out = self.findings(entry("Term", {"Spec": "[spec](../../src/spec.md#no-such)"}))
        self.assertEqual(len(out), 1, out)
        self.assertTrue(out[0].startswith("spec:"))
        self.assertIn("Spec anchor #no-such names no heading in docs/src/spec.md", out[0])


class FreshnessTests(unittest.TestCase):
    """Freshness needs git: the fixture commits the spec and the Code home file on 2026-12-01."""

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.root = self._tmp.name
        project(self.root, entry("Stale", {"Verified": "2026-11-27, spec and code, glossary editor"}),
                entry("Fresh", {"Verified": "2026-12-01, spec and code, glossary editor"}))
        self.git("init", "-q")
        self.git("add", "-A")
        self.git("-c", "commit.gpgsign=false", "commit", "-q", "-m", "fixture", date="2026-12-01T10:00:00+00:00")

    def tearDown(self):
        self._tmp.cleanup()

    def git(self, *args, date=None):
        env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@example.invalid",
                   GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@example.invalid")
        if date:
            env.update(GIT_AUTHOR_DATE=date, GIT_COMMITTER_DATE=date)
        subprocess.run(["git", *args], cwd=self.root, env=env, check=True, capture_output=True)

    def test_older_verified_date_is_reported_per_path(self):
        out, note = kf.check_freshness(self.root)
        self.assertIsNone(note)
        self.assertEqual(len(out), 2, out)
        self.assertTrue(all(f.startswith("fresh:") and "'Stale'" in f for f in out), out)
        text = " ".join(out)
        self.assertIn("predates the last commit to docs/src/spec.md (2026-12-01)", text)
        self.assertIn("predates the last commit to crates/demo/src/lib.rs (2026-12-01)", text)

    def test_equal_date_is_not_reported(self):
        out, _ = kf.check_freshness(self.root)
        self.assertFalse(any("'Fresh'" in f for f in out), out)

    def test_malformed_verified_date_is_reported(self):
        project(self.root, entry("Bad", {"Verified": "soon"}))
        out, _ = kf.check_freshness(self.root)
        self.assertEqual(len(out), 1, out)
        self.assertIn("Verified has no YYYY-MM-DD date", out[0])

    def test_no_git_is_a_note_not_a_finding(self):
        out, note = kf.check_freshness(self.root, git=os.path.join(self.root, "no-such-git"))
        self.assertEqual(out, [])
        self.assertIn("freshness skipped", note)

    def test_not_a_repository_is_a_note(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            project(tmp, entry("Stale"))
            out, note = kf.check_freshness(tmp)
        self.assertEqual(out, [])
        self.assertIn("freshness skipped", note)


class StrategyTests(unittest.TestCase):
    """The field and homonym lists in knowledge_check_fields.py are the ones strategy.md states."""

    def setUp(self):
        self.text = read(os.path.join(kc.ROOT, "docs/knowledge/strategy.md"))

    def test_fields_are_the_template_of_section_5_1(self):
        block = self.text.split("### 5.1 Template", 1)[1].split("```markdown", 1)[1].split("```", 1)[0]
        self.assertEqual(list(kf.FIELDS), re.findall(r"^\| \*\*(.+?)\*\* \|", block, flags=re.M))

    def test_homonyms_are_the_terms_of_section_5_4(self):
        table = self.text.split("### 5.4 ", 1)[1].split("## 6.", 1)[0]
        names = re.findall(r"^\| \*\*(.+?)\*\* \|", table, flags=re.M)
        terms = {t.strip() for name in names for t in name.split("/")}
        self.assertEqual(set(kf.HOMONYMS), terms)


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
