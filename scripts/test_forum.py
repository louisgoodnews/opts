#!/usr/bin/env python3
"""Tests of `agents/forum.py`: who may post what, the header format and the lint.
Run: python3 scripts/test_forum.py"""
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"  # as in test_local_ci.py, never the system temp dir
_SCRATCH.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(ROOT / "scripts" / "agents"))
import forum  # noqa: E402

TEMPLATE = "# Agent forum\n\n---\n\n<!-- Entries start below this line. -->\n"
DEPLOY_BODY = "agent: AGT-001\nworktree: parse-links\nbranch: agent/parse-links"
STAMP_PATTERN = r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}[+-]\d{2}:\d{2}"


class ValidateTests(unittest.TestCase):
    def test_allowed_entries(self):
        for entry in (("AGT-001", "parse-links", "STATUS", "OPTS-251"), ("AGT-001", "parse-links", "DONE", "M-0182"),
                      ("COORD", "main", "WAVE-OPEN", None)):
            self.assertEqual(forum.validate(*entry), [], entry)

    def test_refused_entries(self):
        for entry in (("AGT-001", "parse-links", "DEPLOY", None), ("COORD", "parse-links", "DEPLOY", "OPTS-251"),
                      ("COORD", "main", "STATUS", None), ("AGT-001", "main", "CLAIM", "OPTS-251"),
                      ("AGT-1", "parse-links", "CLAIM", "OPTS-251"), ("AGT-001", "parse-links", "CLAIM", "TASK-001"),
                      ("AGT-001", "parse-links", "CHAT", None)):
            self.assertTrue(forum.validate(*entry), entry)


class FormatTests(unittest.TestCase):
    def test_header_matches_the_contract(self):
        header = forum.format_header("2026-12-02T14:05:00+01:00", "AGT-001", "parse-links", "CLAIM", "OPTS-251")
        self.assertEqual(header, "## 2026-12-02T14:05:00+01:00 | AGT-001 | parse-links | CLAIM OPTS-251")
        self.assertIsNotNone(forum.HEADER.fullmatch(header))

    def test_the_repository_template_has_no_entry(self):
        text = (ROOT / forum.TEMPLATE_RELPATH).read_text(encoding="utf-8")
        self.assertEqual(list(forum.entries(text)), [])


class PostTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        (self.root / "docs" / "agents").mkdir(parents=True)
        (self.root / forum.TEMPLATE_RELPATH).write_text(TEMPLATE, encoding="utf-8")

    def test_post_creates_the_forum_and_appends_a_valid_header(self):
        header = forum.post(self.root, "AGT-001", "parse-links", "STATUS", "OPTS-251", "Started.")
        self.assertRegex(header, rf"^## {STAMP_PATTERN} \| AGT-001 \| parse-links \| STATUS OPTS-251$")
        self.assertIn(header, forum.read_forum(self.root))
        self.assertEqual(forum.lint(self.root), [])

    def test_an_invalid_entry_is_not_written(self):
        with self.assertRaises(forum.ForumError):
            forum.post(self.root, "AGT-001", "main", "STATUS", None, "x")
        self.assertFalse((self.root / forum.FORUM_RELPATH).exists())

    def test_deploy_names_agent_worktree_and_branch(self):
        with self.assertRaises(forum.ForumError):
            forum.post(self.root, "COORD", "main", "DEPLOY", "OPTS-251", "agent: AGT-001")
        forum.post(self.root, "COORD", "main", "DEPLOY", "OPTS-251", DEPLOY_BODY)
        self.assertEqual(forum.find_deploy_agent(self.root, "parse-links"), "AGT-001")
        self.assertIsNone(forum.find_deploy_agent(self.root, "other"))

    def test_lint_reports_a_malformed_header(self):
        self.assertEqual(forum.lint(self.root), [], "no forum yet")
        (self.root / forum.FORUM_RELPATH).write_text("## not a header\n", encoding="utf-8")
        self.assertEqual(len(forum.lint(self.root)), 1)


if __name__ == "__main__":
    unittest.main()
