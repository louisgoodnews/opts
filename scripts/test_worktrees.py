#!/usr/bin/env python3
"""Tests of `agents/worktrees.py` on a real repository in a temporary folder: a worktree is removed only
when it is clean, merged into `master` and reported DONE after it was created. Run: python3 scripts/test_worktrees.py"""
import contextlib
import datetime
import io
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"  # as in test_local_ci.py, never the system temp dir
_SCRATCH.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(ROOT / "scripts" / "agents"))
import worktrees  # noqa: E402

TEMPLATE = "# Agent forum\n\n<!-- Entries start below this line. -->\n"
DEPLOY = ("\n## 2026-12-02T14:00:00+01:00 | COORD | main | DEPLOY OPTS-001\n\n"
          "agent: AGT-001\nworktree: links\nbranch: agent/links\n")
DONE = "\n## 2026-12-02T15:00:00+01:00 | AGT-001 | links | DONE OPTS-001\n\nMerged.\n"
REMOVED = "\n## 2026-12-02T15:10:00+01:00 | AGT-001 | links | REMOVED\n\nRemoved.\n"
CREATED = "2026-12-02T14:05:00+01:00"  # between DEPLOY and DONE


def git(cwd, *args):
    return subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@example.com", *args],
                          cwd=cwd, check=True, capture_output=True, text=True).stdout


def commit_file(cwd, name):
    (cwd / name).write_text(name + "\n", encoding="utf-8")
    git(cwd, "add", "-A")
    git(cwd, "commit", "-q", "-m", f"Add {name}")


class RemoveMergedTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve() / "opts"
        self.root.mkdir()
        git(self.root, "init", "-q", "-b", "master")
        (self.root / "docs/agents").mkdir(parents=True)
        (self.root / "docs/agents/FORUM.template.md").write_text(TEMPLATE, encoding="utf-8")
        commit_file(self.root, "README.md")
        self.forum = self.root / "docs/agents/FORUM.md"
        self.forum.write_text(TEMPLATE + DEPLOY + DONE, encoding="utf-8")
        self.worktree = self.root.parent / "opts-wt-links"
        git(self.root, "worktree", "add", "-q", str(self.worktree), "-b", "agent/links", "master")
        self.set_created(CREATED)

    def set_created(self, stamp):
        """Date the worktree: git writes its file `.git` when it creates it."""
        time = datetime.datetime.fromisoformat(stamp).timestamp()
        os.utime(self.worktree / ".git", (time, time))

    def merge_work(self):
        commit_file(self.worktree, "feature.txt")
        git(self.root, "merge", "-q", "--ff-only", "agent/links")

    def remove(self, dry_run=False):
        with contextlib.redirect_stdout(io.StringIO()):
            return worktrees.remove_merged(self.root, "master", dry_run)

    def assert_kept(self):
        self.assertEqual(self.remove(), 0)
        self.assertTrue(self.worktree.exists())

    def test_a_merged_worktree_is_removed_with_its_branch_and_recorded(self):
        self.merge_work()
        self.assertEqual(self.remove(dry_run=True), 1)
        self.assertTrue(self.worktree.exists(), "a dry run removes nothing")
        self.assertEqual(self.remove(), 1)
        self.assertFalse(self.worktree.exists())
        self.assertEqual(git(self.root, "branch", "--list", "agent/links").strip(), "")
        self.assertIn("| AGT-001 | links | REMOVED", self.forum.read_text(encoding="utf-8"))

    def test_the_pushed_master_is_preferred_to_the_local_one(self):
        self.assertEqual(worktrees.default_base(self.root), "master")
        git(self.root, "update-ref", "refs/remotes/origin/master", "master")
        self.assertEqual(worktrees.default_base(self.root), "origin/master")

    def test_uncommitted_work_is_kept(self):
        self.merge_work()
        (self.worktree / "scratch.txt").write_text("unsaved\n", encoding="utf-8")
        self.assert_kept()

    def test_an_unmerged_branch_is_kept(self):
        commit_file(self.worktree, "feature.txt")
        self.assert_kept()

    def test_a_new_worktree_without_a_done_entry_is_kept(self):
        self.forum.write_text(TEMPLATE + DEPLOY, encoding="utf-8")
        self.assert_kept()

    def test_a_done_entry_of_an_earlier_deployment_does_not_count(self):
        later = DEPLOY.replace("T14:00", "T16:00")
        for name, text in (("removed", DEPLOY + DONE + REMOVED), ("deployed again", DEPLOY + DONE + REMOVED + later),
                           ("deployed again, not removed", DEPLOY + DONE + later)):
            with self.subTest(name):
                self.forum.write_text(TEMPLATE + text, encoding="utf-8")
                self.assert_kept()
        self.forum.write_text(TEMPLATE + DEPLOY + DONE + REMOVED + later + DONE.replace("T15:", "T17:"), encoding="utf-8")
        self.assertEqual(self.remove(), 1, "the DONE of the second deployment counts")

    def test_a_worktree_created_after_the_done_entry_is_kept(self):
        self.set_created("2026-12-02T15:00:01+01:00")
        self.assert_kept()

    def test_an_unclear_order_of_the_entries_keeps_the_worktree(self):
        for name, text in (("clock went back", DEPLOY.replace("T14:00", "T15:30") + DONE),
                           ("same second", DEPLOY.replace("T14:00", "T15:00") + DONE),
                           ("no UTC offset", DEPLOY + DONE.replace("+01:00", "")),
                           ("bad time", DEPLOY.replace("2026-12-02T14:00:00+01:00", "yesterday") + DONE),
                           ("malformed header", DEPLOY + DONE + "\n## DEPLOY links again\n")):
            with self.subTest(name):
                self.forum.write_text(TEMPLATE + text, encoding="utf-8")
                self.assert_kept()

    def test_an_unreadable_header_before_the_done_entry_does_not_matter(self):
        self.forum.write_text(TEMPLATE + "\n## A heading in a message\n" + DEPLOY + DONE, encoding="utf-8")
        self.assertEqual(self.remove(), 1)

    def test_untracked_files_are_seen_when_git_is_configured_to_hide_them(self):
        self.merge_work()
        git(self.root, "config", "status.showUntrackedFiles", "no")
        (self.worktree / "scratch.txt").write_text("unsaved\n", encoding="utf-8")
        self.assert_kept()

    def test_ignored_files_are_kept_unless_they_are_build_output(self):
        (self.worktree / ".gitignore").write_text("/target\n__pycache__/\n/local\n*.log\n", encoding="utf-8")
        self.merge_work()
        for folder in ("target/debug", "scripts/__pycache__"):
            (self.worktree / folder).mkdir(parents=True)
            (self.worktree / folder / "out.log").write_text("built\n", encoding="utf-8")
        for name in ("local/notes.md", "run.log"):
            with self.subTest(name):
                path = self.worktree / name
                path.parent.mkdir(exist_ok=True)
                path.write_text("only copy\n", encoding="utf-8")
                reason = worktrees.keep_reason(self.root, self.worktree, "master")
                self.assertIn(name.split("/")[0], reason or "removable")
                self.assert_kept()
                path.unlink()
                if path.parent != self.worktree:
                    path.parent.rmdir()
        self.assertEqual(self.remove(), 1, "build output does not keep a worktree")

    def test_a_worktree_on_another_branch_or_name_is_kept(self):
        self.merge_work()
        git(self.worktree, "checkout", "-q", "--detach")
        self.assert_kept()
        other = self.root.parent / "elsewhere"
        git(self.root, "worktree", "add", "-q", str(other), "-b", "agent/elsewhere", "master")
        self.assertEqual(worktrees.worktree_dirs(self.root), [self.worktree])


if __name__ == "__main__":
    unittest.main()
