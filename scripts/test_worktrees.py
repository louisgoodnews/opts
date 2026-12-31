#!/usr/bin/env python3
"""Tests of `agents/worktrees.py` on a real repository in a temporary folder: a worktree is removed only
when it is clean, merged into `master` and reported DONE. Run: python3 scripts/test_worktrees.py"""
import contextlib
import io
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
DEPLOY = ("\n## 2026-12-02T14:00:00+01:00 | COORD | main | DEPLOY ISS-001\n\n"
          "agent: AGT-001\nworktree: links\nbranch: agent/links\n")
DONE = "\n## 2026-12-02T15:00:00+01:00 | AGT-001 | links | DONE ISS-001\n\nMerged.\n"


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

    def test_a_worktree_on_another_branch_or_name_is_kept(self):
        self.merge_work()
        git(self.worktree, "checkout", "-q", "--detach")
        self.assert_kept()
        other = self.root.parent / "elsewhere"
        git(self.root, "worktree", "add", "-q", str(other), "-b", "agent/elsewhere", "master")
        self.assertEqual(worktrees.worktree_dirs(self.root), [self.worktree])


if __name__ == "__main__":
    unittest.main()
