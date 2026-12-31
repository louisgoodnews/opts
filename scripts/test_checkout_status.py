#!/usr/bin/env python3
"""Tests of `scripts/checkout_status.py` on a temporary repository with a remote and worktrees: behind, ahead, dirty,
merged branch, detached HEAD, missing folder, --fetch and --main. Run: python3 scripts/test_checkout_status.py"""
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "scripts" / "checkout_status.py"
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"  # as in test_worktrees.py, never the system temp dir
_SCRATCH.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(SCRIPT.parent))
import checkout_status  # noqa: E402


def git(cwd, *args):
    return subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@example.com", *args],
                          cwd=cwd, check=True, capture_output=True, text=True).stdout


def commit_file(cwd, name):
    (cwd / name).write_text(name + "\n", encoding="utf-8")
    git(cwd, "add", "-A")
    git(cwd, "commit", "-q", "-m", f"Add {name}")


class CheckoutStatusTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(tmp.cleanup)
        self.base = Path(tmp.name).resolve()
        self.remote = self.base / "origin.git"
        git(self.base, "init", "-q", "--bare", "-b", "master", str(self.remote))
        self.main = self.base / "opts"
        git(self.base, "init", "-q", "-b", "master", str(self.main))
        git(self.main, "remote", "add", "origin", str(self.remote))
        commit_file(self.main, "README.md")
        git(self.main, "push", "-q", "origin", "master")
        git(self.main, "fetch", "-q", "origin")

    def push_from_elsewhere(self, name):
        """Another clone pushes a commit to origin/master, as an agent's merge does. The main checkout only sees it after a fetch."""
        other = self.base / "other"
        if not other.exists():
            git(self.base, "clone", "-q", str(self.remote), str(other))
        commit_file(other, name)
        git(other, "push", "-q", "origin", "master")

    def add_worktree(self, name, branch=None, detach=False):
        path = self.base / f"opts-wt-{name}"
        if detach:
            git(self.main, "worktree", "add", "-q", "--detach", str(path), "master")
        else:
            git(self.main, "worktree", "add", "-q", "-b", branch, str(path), "master")
        return path

    def status(self, fetch=False):
        return {co.path.name: co for co in checkout_status.gather(self.main, fetch)}

    def run_script(self, *args):
        done = subprocess.run([sys.executable, str(SCRIPT), *args], cwd=self.main,
                              capture_output=True, text=True, encoding="utf-8")
        return done.returncode, done.stdout + done.stderr

    def test_behind_main_exits_1_and_names_the_command(self):
        self.push_from_elsewhere("new.txt")
        git(self.main, "fetch", "-q", "origin")
        main = self.status()["opts"]
        self.assertEqual((main.state, main.behind, main.ahead), ("ok", 1, 0))
        code, out = self.run_script("--main")
        self.assertEqual(code, 1, out)
        self.assertIn(f"git -C {self.main} merge --ff-only origin/master", out)

    def test_fetch_updates_the_local_ref_before_counting(self):
        self.push_from_elsewhere("new.txt")
        self.assertEqual(self.status()["opts"].behind, 0)  # local origin/master is still old
        self.assertEqual(self.status(fetch=True)["opts"].behind, 1)
        code, out = self.run_script("--main", "--fetch")
        self.assertEqual(code, 1, out)

    def test_ahead_only_is_not_behind(self):
        commit_file(self.main, "local.txt")
        main = self.status()["opts"]
        self.assertEqual((main.behind, main.ahead), (0, 1))
        code, out = self.run_script("--main")
        self.assertEqual(code, 0, out)
        self.assertNotIn("merge --ff-only", out)

    def test_behind_but_dirty_gives_no_command(self):
        self.push_from_elsewhere("new.txt")
        git(self.main, "fetch", "-q", "origin")
        (self.main / "README.md").write_text("changed\n", encoding="utf-8")
        main = self.status()["opts"]
        self.assertTrue(main.dirty)
        code, out = self.run_script("--main")
        self.assertEqual(code, 1, out)
        self.assertIn("changed files", out)
        self.assertNotIn("merge --ff-only", out)

    def test_dirty_worktree_is_flagged(self):
        wt = self.add_worktree("dirty", "agent/dirty")
        (wt / "README.md").write_text("changed\n", encoding="utf-8")
        co = self.status()["opts-wt-dirty"]
        self.assertTrue(co.dirty)
        self.assertEqual((co.behind, co.ahead), (0, 0))
        self.assertFalse(co.merged)  # removing it would lose the change

    def test_branch_contained_in_master_is_a_removal_candidate(self):
        self.add_worktree("done", "agent/done")
        co = self.status()["opts-wt-done"]
        self.assertEqual((co.branch, co.ahead, co.behind), ("agent/done", 0, 0))
        self.assertTrue(co.merged)
        self.assertFalse(self.status()["opts"].merged)  # the main checkout is never a candidate

    def test_branch_with_own_commit_is_not_merged(self):
        wt = self.add_worktree("work", "agent/work")
        commit_file(wt, "work.txt")
        co = self.status()["opts-wt-work"]
        self.assertEqual(co.ahead, 1)
        self.assertFalse(co.merged)

    def test_detached_head_is_reported_without_a_crash(self):
        self.add_worktree("detached", detach=True)
        co = self.status()["opts-wt-detached"]
        self.assertIsNone(co.branch)
        self.assertEqual(co.state, "ok")
        code, out = self.run_script()
        self.assertEqual(code, 0, out)
        self.assertIn("(detached ", out)
        self.assertNotIn("Traceback", out)

    def test_missing_folder_is_named_not_a_crash(self):
        wt = self.add_worktree("gone", "agent/gone")
        shutil.rmtree(wt)
        co = self.status()["opts-wt-gone"]
        self.assertEqual(co.state, "missing")
        code, out = self.run_script()
        self.assertEqual(code, 0, out)
        self.assertIn("folder missing", out)
        self.assertNotIn("Traceback", out)

    def test_parse_worktrees_reads_flag_lines(self):
        text = ("worktree /a\nHEAD 1111111\nbranch refs/heads/master\n\n"
                "worktree /b\nHEAD 2222222\ndetached\n\n"
                "worktree /c\nHEAD 3333333\nbranch refs/heads/agent/x\nprunable gitdir file points nowhere\n\n"
                "worktree /d\nbare\n")
        records = checkout_status.parse_worktrees(text)
        self.assertEqual([r["worktree"] for r in records], ["/a", "/b", "/c", "/d"])
        self.assertIn("detached", records[1])
        self.assertIn("prunable", records[2])
        self.assertIn("bare", records[3])


if __name__ == "__main__":
    unittest.main()
