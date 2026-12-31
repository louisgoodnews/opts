#!/usr/bin/env python3
"""Tests of `planning/board_status.py` (ISS-250): which card belongs to which issue, every kind of
contradiction, mentions, several cards, and the known list of `check`.
Run: python3 scripts/test_board_status.py"""
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"  # as in test_planning.py, never the system temp dir
_SCRATCH.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(ROOT / "scripts" / "planning"))
import board_status  # noqa: E402

BOARD_PATH = "docs/planning/BOARD.md"
KNOWN_PATH = "docs/planning/board-status-known.txt"


def write_issue(root: Path, issue: str, status: str) -> None:
    folder = root / "docs/planning/issues/tasks"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{issue}-x.md").write_text(f'---\nid: {issue}\ntype: task\ntitle: "x"\nstatus: {status}\n---\n',
                                          encoding="utf-8")


def make_repo(root: Path, issues: dict, cards: list, known: str = "") -> None:
    for issue, status in issues.items():
        write_issue(root, issue, status)
    board = root / BOARD_PATH
    board.parent.mkdir(parents=True, exist_ok=True)
    board.write_text("# Board\n\n" + "\n".join(cards) + "\n", encoding="utf-8")
    (root / KNOWN_PATH).write_text(known, encoding="utf-8")


def run(root: Path, *args: str) -> tuple:
    out = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
        code = board_status.main(["board_status.py", *args], root)
    return code, out.getvalue()


class OwnerTests(unittest.TestCase):
    def test_a_bold_title_that_starts_with_the_id_is_the_owner(self):
        self.assertEqual(board_status.owners_of("🟡 **ISS-001: title** — x"), ["ISS-001"])

    def test_an_id_later_in_the_title_is_a_mention(self):
        line = "🟡 **Follow-up of ISS-167: writes per frame** — [ISS-236](issues/tasks/ISS-236-x.md)"
        self.assertEqual(board_status.owners_of(line), ["ISS-236"])

    def test_without_a_leading_id_the_first_issue_link_is_the_owner(self):
        line = "🟢 **RG-03 Collision** — [M-0171](../src/roadmap/phase-18/M-0171.md) · [ISS-044](issues/tasks/ISS-044-x.md)"
        self.assertEqual(board_status.owners_of(line), ["ISS-044"])

    def test_an_id_in_plain_text_is_not_an_owner(self):
        self.assertEqual(board_status.owners_of("🟠 **Battery-off path** (ISS-014; [M-0160](../x/M-0160.md))"), [])


class MarkerTests(unittest.TestCase):
    def check_one(self, status: str, marker: str, text: str = "") -> list:
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            root = Path(tmp)
            make_repo(root, {"ISS-001": status}, [f"- [{marker}] 🟡 **ISS-001: t** {text}"])
            problems, _ = board_status.compare(board_status.planning.load(root, []),
                                               board_status.board_cards(root / BOARD_PATH))
            return problems.get("ISS-001", [])

    def test_matching_markers_pass(self):
        self.assertEqual(self.check_one("done", "x"), [])
        self.assertEqual(self.check_one("in-progress", "~"), [])
        self.assertEqual(self.check_one("blocked", "~"), [])
        self.assertEqual(self.check_one("backlog", " "), [])
        self.assertEqual(self.check_one("ready", " "), [])
        self.assertEqual(self.check_one("dropped", "x", "dropped 2026-11-27"), [])

    def test_done_with_a_partial_marker_is_a_contradiction(self):
        self.assertEqual(len(self.check_one("done", "~")), 1)

    def test_in_progress_with_an_empty_marker_is_a_contradiction(self):
        self.assertEqual(len(self.check_one("in-progress", " ")), 1)

    def test_blocked_with_a_checked_marker_is_a_contradiction(self):
        self.assertEqual(len(self.check_one("blocked", "x")), 1)

    def test_backlog_with_a_partial_marker_is_a_contradiction(self):
        self.assertEqual(len(self.check_one("backlog", "~")), 1)

    def test_dropped_needs_the_word_dropped_on_a_checked_card(self):
        self.assertEqual(len(self.check_one("dropped", "x", "archived")), 1)
        self.assertEqual(len(self.check_one("dropped", "~", "dropped")), 1)


class CardTests(unittest.TestCase):
    def test_a_mention_in_another_card_is_not_compared(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            root = Path(tmp)
            make_repo(root, {"ISS-002": "done"}, ["- [ ] 🟡 **M-0001 Milestone** — waits for ISS-002"])
            problems, no_card = board_status.compare(board_status.planning.load(root, []),
                                                     board_status.board_cards(root / BOARD_PATH))
            self.assertEqual(problems, {})
            self.assertEqual(no_card, ["ISS-002"])

    def test_several_cards_are_fine_when_one_fits(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            root = Path(tmp)
            make_repo(root, {"ISS-003": "done"}, ["- [~] 🟡 **ISS-003: a** — x", "- [x] 🟡 **ISS-003: b** — y"])
            problems, _ = board_status.compare(board_status.planning.load(root, []),
                                               board_status.board_cards(root / BOARD_PATH))
            self.assertEqual(problems, {})

    def test_several_cards_are_all_listed_when_none_fits(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            root = Path(tmp)
            make_repo(root, {"ISS-003": "done"}, ["- [~] 🟡 **ISS-003: a** — x", "- [ ] 🟡 **ISS-003: b** — y"])
            problems, _ = board_status.compare(board_status.planning.load(root, []),
                                               board_status.board_cards(root / BOARD_PATH))
            self.assertEqual([r.split(",")[0] for r in problems["ISS-003"]], ["line 3 [~]", "line 4 [ ]"])


class CommandTests(unittest.TestCase):
    def test_report_prints_contradictions_and_exits_zero(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            root = Path(tmp)
            make_repo(root, {"ISS-004": "done"}, ["- [~] 🟡 **ISS-004: a** — x"])
            code, out = run(root, "report")
            self.assertEqual(code, 0)
            self.assertIn("ISS-004: status done; line 3 [~]", out)

    def test_check_fails_for_an_unexplained_contradiction(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            root = Path(tmp)
            make_repo(root, {"ISS-004": "done"}, ["- [~] 🟡 **ISS-004: a** — x"])
            self.assertEqual(run(root, "check")[0], 1)

    def test_check_passes_when_the_known_list_explains_it(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            root = Path(tmp)
            make_repo(root, {"ISS-004": "done"}, ["- [~] 🟡 **ISS-004: a** — x"],
                      known="ISS-004 the board line is wrong, fix pending\n")
            self.assertEqual(run(root, "check")[0], 0)

    def test_check_fails_for_a_stale_known_line(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            root = Path(tmp)
            make_repo(root, {"ISS-004": "done"}, ["- [x] 🟡 **ISS-004: a** — x"],
                      known="ISS-004 explained once\n")
            code, out = run(root, "check")
            self.assertEqual(code, 1)
            self.assertIn("stale: ISS-004", out)

    def test_comments_in_the_known_list_are_ignored(self):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            root = Path(tmp)
            make_repo(root, {"ISS-004": "done"}, ["- [x] 🟡 **ISS-004: a** — x"], known="# a comment\n")
            self.assertEqual(run(root, "check")[0], 0)

    def test_the_repository_board_passes_check(self):
        self.assertEqual(run(ROOT, "check")[0], 0)

    def test_an_unknown_argument_prints_the_usage(self):
        self.assertEqual(run(ROOT, "frobnicate")[0], 2)


if __name__ == "__main__":
    unittest.main()
