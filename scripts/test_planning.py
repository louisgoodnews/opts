#!/usr/bin/env python3
"""Tests of `planning/planning.py` (decision 0093): parsing, every validation rule and the generated views.
Run: python3 scripts/test_planning.py"""
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"  # as in test_local_ci.py, never the system temp dir
_SCRATCH.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(ROOT / "scripts" / "planning"))
import planning  # noqa: E402

FIELDS = {"id": "OPTS-001", "type": "task", "title": '"A title"', "status": "backlog", "resolution": "null",
          "priority": "medium", "severity": "null", "milestone": "null", "blocked_by": "[]", "relates_to": "[]",
          "commits": "[]", "labels": "[]", "created": "2026-12-01", "updated": "2026-12-02"}
TABLE = "\n| Field | Value |\n| :--- | :--- |\n| **Status** | {} |\n"


class ParseTests(unittest.TestCase):
    def test_null_list_and_comment_forms(self):
        self.assertIsNone(planning.parse_value(" null  # or a value"))
        self.assertIsNone(planning.parse_value(" ~"))
        self.assertIsNone(planning.parse_value(""))
        self.assertEqual(planning.parse_value(" []  # e.g. [OPTS-001]"), [])
        self.assertEqual(planning.parse_value(" [OPTS-001, OPTS-002]  # links"), ["OPTS-001", "OPTS-002"])
        self.assertEqual(planning.parse_value(" M-0182  # or null"), "M-0182")

    def test_a_double_quoted_value_keeps_quotes_and_hashes(self):
        self.assertEqual(planning.parse_value(r' "mode 3 as \"blend\" # not a comment"  # comment'),
                         'mode 3 as "blend" # not a comment')

    def test_a_hash_inside_quotes_is_not_a_comment(self):
        for raw, value in ((" 'it # x'", "it # x"), (" 'it # x'  # comment", "it # x"),
                           (" ['a # b', \"c # d\"]  # comment", ["a # b", "c # d"]), (" don't  # it's a comment", "don't"),
                           (" a#b", "a#b"), (" # only a comment", None)):
            self.assertEqual(planning.parse_value(raw), value, raw)
        with self.assertRaises(ValueError):
            planning.parse_value(" 'it # x")

    def test_the_body_is_not_data_and_a_missing_block_is_an_error(self):
        self.assertEqual(planning.parse_frontmatter("---\nid: OPTS-001\n---\n\n# Body: no\n"), {"id": "OPTS-001"})
        with self.assertRaises(ValueError):
            planning.parse_frontmatter("# No frontmatter\n")

    def test_only_the_first_table_is_read(self):
        rows = planning.table_rows(TABLE.format("open") + "\ntext\n\n| **Priority** | P0 |\n")
        self.assertEqual(rows, {"Status": "open"})

    def test_status_words(self):
        for row, word in (("done: commit", "done"), ("in progress 2026", "in progress"), ("doner", None),
                          ("partly done", "partly done"), ("", None)):
            self.assertEqual(planning.status_word(row), word, row)


class Fixture(unittest.TestCase):
    """A small planning folder in a temporary repository root."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        milestone = self.root / "docs/src/roadmap/phase-19/M-0182.md"
        milestone.parent.mkdir(parents=True)
        milestone.write_text("# M-0182\n", encoding="utf-8")

    def add(self, folder="tasks", name=None, body="", **fields):
        values = {**FIELDS, **fields}
        path = self.root / "docs/planning/issues" / folder / (name or f"{values['id']}-x.md")
        path.parent.mkdir(parents=True, exist_ok=True)
        block = "".join(f"{k}: {v}\n" for k, v in values.items() if v is not ...)
        path.write_text(f"---\n{block}---\n\n# {values['id']}: A title\n{body}", encoding="utf-8")
        return path

    def problems(self):
        return "\n".join(planning.validate(self.root)[1])

    def run_main(self, command):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            return planning.main(["planning.py", command], self.root), out.getvalue()


class ValidateTests(Fixture):
    def expect(self, text, folder="tasks", **fields):
        path = self.add(folder, **fields)
        self.assertIn(text, self.problems())
        path.unlink()

    def test_a_valid_issue_has_no_problem(self):
        self.add(milestone="M-0182", body=TABLE.format("open: x"))
        self.assertEqual(self.problems(), "")

    def test_each_wrong_value_is_named(self):
        self.expect("unknown type", type="chore")
        self.expect("belong in docs/planning/issues/bugs", type="bug")
        self.expect("must look like OPTS-000", id="TASK-001")
        self.expect("file name must start with OPTS-001-", name="OPTS-002-x.md")
        self.expect("title is required", title="null")
        self.expect("status 'open' must be one of", status="open")
        self.expect("priority must be one of", priority="P1")
        self.expect("severity must be null or one of", severity="huge")
        self.expect("is not a hash", commits="[later]")
        self.expect("created must be a date", created="yesterday")
        self.expect("blocked_by must be a list", blocked_by="OPTS-001")
        self.expect("field 'updated' is missing", updated=...)

    def test_a_list_in_a_single_value_field_is_named_with_its_file(self):
        for name in ("epic", "milestone", "created", "updated", "id", "type", "title", "status", "resolution",
                     "priority", "severity"):
            with self.subTest(name):
                self.expect(f"docs/planning/issues/tasks/x.md: {name} must be a single value, not a list",
                            name="x.md", **{name: "[OPTS-001]"})

    def test_resolution_follows_the_status(self):
        self.expect("needs a resolution", status="done")
        self.expect("resolution must be null", resolution="completed")
        self.add(status="done", resolution="completed")
        self.assertEqual(self.problems(), "")

    def test_references_must_exist(self):
        self.expect("blocked_by refers to unknown OPTS-009", blocked_by="[OPTS-009]")
        self.expect("relates_to refers to unknown OPTS-009", relates_to="[OPTS-009]")
        self.expect("milestone M-9999 has no file", milestone="M-9999")
        self.expect("epic must refer to an epic", epic="OPTS-001")

    def test_an_id_is_used_once_across_all_folders(self):
        self.add()
        self.add("bugs", type="bug")
        self.assertIn("duplicate id OPTS-001", self.problems())

    def test_frontmatter_and_table_status_must_agree(self):
        self.expect("disagrees with the table's Status 'done'", body=TABLE.format("done: `abc1234`"))
        self.expect("must start with one of", body=TABLE.format("maybe"))
        self.expect("add the label deferred", body=TABLE.format("deferred: later"))
        self.add(labels="[deferred]", body=TABLE.format("deferred: later"))
        self.assertEqual(self.problems(), "")

    def test_files_at_the_old_places_are_refused(self):
        old = self.root / "docs/dev/issues"
        old.mkdir(parents=True)
        (old / "README.md").write_text("# Moved\n", encoding="utf-8")
        (self.root / "docs/dev/BOARD.md").write_text("# Moved\n", encoding="utf-8")
        self.assertEqual(self.problems(), "")
        (old / "OPTS-009-x.md").write_text("# OPTS-009: x\n", encoding="utf-8")
        (self.root / "docs/dev/BOARD.md").write_text("# Moved\n\n- [x] a card\n", encoding="utf-8")
        self.assertIn("docs/dev/issues/OPTS-009-x.md: issues moved", self.problems())
        self.assertIn("this is a stub", self.problems())


class TemplateTests(unittest.TestCase):
    def test_every_type_has_a_template_with_valid_values(self):
        for kind in planning.FOLDERS:
            data = planning.parse_frontmatter((ROOT / f"docs/planning/templates/{kind}.md").read_text(encoding="utf-8"))
            self.assertEqual(set(planning.REQUIRED) - set(data), set(), kind)
            self.assertEqual((data["type"], data["resolution"]), (kind, None))
            self.assertIn(data["status"], planning.STATUSES)
            self.assertIn(data["priority"], planning.PRIORITIES)
            self.assertIn(data["severity"], planning.SEVERITIES + [None])


class ViewTests(Fixture):
    def fill(self):
        self.add(id="OPTS-001", priority="low", blocked_by="[OPTS-002, OPTS-004]")
        self.add(id="OPTS-002", priority="medium", title='"a | b"')
        self.add("bugs", id="OPTS-003", type="bug", priority="medium", severity="major")
        self.add(id="OPTS-004", status="done", resolution="obsolete", priority="critical")

    def test_open_issues_are_ranked_by_priority_severity_and_id(self):
        self.fill()
        text = planning.render_priority(planning.validate(self.root)[0])
        rows = [line for line in text.splitlines() if line.startswith("| ") and "OPTS-" in line]
        self.assertEqual([r.split("[")[1][:8] for r in rows], ["OPTS-003", "OPTS-002", "OPTS-001"])
        self.assertIn(r"a \| b", rows[1])
        self.assertTrue(rows[2].endswith("| OPTS-002 |"), "a closed blocker is not listed")

    def test_the_kanban_view_has_every_issue_in_its_column(self):
        self.fill()
        text = planning.render_issues(planning.validate(self.root)[0])
        self.assertIn("## Backlog (3)", text)
        self.assertIn("## Ready (0)\n\n_None._", text)
        closed = text.split("## Closed (1)")[1]
        self.assertIn("[OPTS-004](issues/tasks/OPTS-004-x.md) A title · task · critical · obsolete", closed)

    def test_check_fails_until_the_views_are_generated(self):
        self.fill()
        self.assertEqual(self.run_main("check")[0], 1)
        self.assertEqual(self.run_main("generate")[0], 0)
        self.assertEqual(self.run_main("check")[0], 0)
        self.add(id="OPTS-005")
        code, out = self.run_main("check")
        self.assertEqual(code, 1)
        self.assertIn("out of date: ISSUES.md, PRIORITY-LIST.md", out)

    def test_nothing_is_generated_from_invalid_files(self):
        self.add(priority="P1")
        self.assertEqual(self.run_main("generate")[0], 1)
        self.assertFalse((self.root / "docs/planning/ISSUES.md").exists())

    def test_a_wrong_command_prints_the_usage(self):
        self.assertEqual(self.run_main("fix")[0], 2)


if __name__ == "__main__":
    unittest.main()
