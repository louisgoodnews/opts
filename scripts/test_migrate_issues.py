#!/usr/bin/env python3
"""Tests of `planning/migrate_issues.py` (decision 0093): what is read from an issue's heading and table,
and that the text of the file stays as it is. Run: python3 scripts/test_migrate_issues.py"""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts" / "planning"))
import migrate_issues as migrate  # noqa: E402
import planning  # noqa: E402

ISSUE = """# OPTS-007: Label says "blend" # twice

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-007 |
| **Severity** | major (safety) |
| **Milestone** | [M-0043](../../src/roadmap/phase-5/M-0043.md) CLI; see [M-0044](x.md) |
| **Status** | in progress: `0c6f1fbb` and `deadbeef`; blocked by [OPTS-008](OPTS-008-x.md) (it), see OPTS-009, OPTS-099 |

## Problem
"""
KNOWN = {"OPTS-007", "OPTS-008", "OPTS-009"}


def block(text=ISSUE):
    return migrate.frontmatter(text, KNOWN, {"0c6f1fbb"}, ("2026-11-22", "2026-12-01"))


class FrontmatterTests(unittest.TestCase):
    def test_fields_come_from_the_heading_the_table_and_git(self):
        data = planning.parse_frontmatter(block())
        self.assertEqual(data["title"], 'Label says "blend" # twice')
        self.assertEqual((data["type"], data["status"], data["resolution"]), ("bug", "in-progress", None))
        self.assertEqual((data["priority"], data["severity"], data["milestone"]), ("high", "major", "M-0043"))
        self.assertEqual((data["blocked_by"], data["relates_to"]), (["OPTS-008"], ["OPTS-009"]))
        self.assertEqual(data["commits"], ["0c6f1fbb"], "a token git does not resolve is not a commit")
        self.assertEqual((data["created"], data["updated"]), ("2026-11-22", "2026-12-01"))

    def test_every_required_field_is_written_and_the_text_is_unchanged(self):
        self.assertEqual(set(planning.REQUIRED) - set(planning.parse_frontmatter(block())), set())
        self.assertEqual(planning.body_of(block() + ISSUE).lstrip("\n"), ISSUE)

    def test_a_file_without_heading_or_status_is_an_error(self):
        for text in ("# Notes\n", "# OPTS-007: x\n\n| **Status** | maybe |\n"):
            with self.assertRaises(ValueError):
                block(text)


class RuleTests(unittest.TestCase):
    def test_types(self):
        for title, rows, want in (
                ("Epic: x", {}, "epic"), ("x", {"Kind": "epic"}, "epic"), ("x", {"Kind": "research"}, "task"),
                ("x", {"Severity": "feature (player)"}, "story"), ("x", {"Epic": "[OPTS-200](x)"}, "story"),
                ("Battery-off path untested", {"Severity": "major (correctness)"}, "gap"),
                ("x", {"Severity": "major (player)"}, "bug"), ("The pane does not scroll", {}, "bug"),
                ("Reader for `.rdy` files", {"Severity": "minor (format coverage)"}, "task")):
            self.assertEqual(migrate.type_of(title, rows)[0], want, title)

    def test_statuses(self):
        for row, want in (("open: x", "backlog"), ("in review: x", "in-progress"), ("partly done x", "in-progress"),
                          ("blocked (x)", "blocked"), ("done 2026", "done"), ("deferred: x", "backlog"),
                          ("superseded: x", "dropped"), ("decided x. Open: y", "backlog"), ("decided x.", "done")):
            self.assertEqual(migrate.status_of({"Status": row})[0], want, row)

    def test_every_status_word_agrees_with_the_check(self):
        for word in planning.TABLE_STATUS:
            self.assertIn(migrate.status_of({"Status": word})[0], planning.TABLE_STATUS[word])

    def test_resolutions(self):
        for status, row, want in (("backlog", "open", None), ("done", "done: x", "completed"),
                                  ("dropped", "superseded", "obsolete"), ("done", "done: closed as obsolete", "obsolete"),
                                  ("done", "done: closed as won't do", "wont-do")):
            self.assertEqual(migrate.resolution_of(status, {"Status": row}), want, row)

    def test_priorities(self):
        for rows, want in (({"Priority": "P0"}, "critical"), ({"Priority": "P3 (x)"}, "low"),
                           ({"Severity": "blocker (safety)"}, "critical"), ({"Severity": "minor"}, "low"),
                           ({"Severity": "feature (epic)"}, "medium"), ({}, "medium")):
            self.assertEqual(migrate.priority_of(rows)[0], want, rows)

    def test_a_milestone_the_issue_left_is_not_its_milestone(self):
        for row in ("none; moved from [M-0159](x.md)", "none yet", "Phase 6; depends on [M-0051](x.md)"):
            self.assertIsNone(migrate.milestone_of({"Milestone": row}), row)


if __name__ == "__main__":
    unittest.main()
