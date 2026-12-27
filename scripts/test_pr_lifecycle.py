#!/usr/bin/env python3
"""Tests of the local PR lifecycle (scripts/prflow/): the record store, the gate's rule and log
parsing, the policies, the GitHub adapter's argv and dry-run, and the lifecycle steps on a real
temporary repository with a fake GitHub. Nothing here runs the real CI or calls GitHub.
Run: python3 scripts/test_pr_lifecycle.py"""
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

from prflow import cli, gate, git, lifecycle, policy, store  # noqa: E402
from prflow.gh import FOOTER, GitHub, GitHubError  # noqa: E402

# Scratch for temporary repositories: under HOME, never the system temp directory (CLAUDE.md 3).
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)

SHA = "0123456789abcdef0123456789abcdef01234567"

PASS_LOG = """\
[10:00:00] RESULT pass
=== Summary ===
PASS   10-hygiene            1 s  target/local-ci/x/10-hygiene.log
SKIP   45-deny               0 s  target/local-ci/x/45-deny.log
Local CI PASSED in 22 s: 0 failed, 1 skipped, commit 0123456789ab
"""


def summary_line(passed: bool, failed: int, skipped: int, sha: str) -> str:
    state = "PASSED" if passed else "FAILED"
    return f"Local CI {state} in 9 s: {failed} failed, {skipped} skipped, commit {sha[:8]}\n"


class FakeGitHub:
    """Answers the calls the lifecycle makes; records every write."""

    def __init__(self, pr=None):
        self.pr = pr
        self.writes = []
        self.planned_writes = []

    def find_open_pr(self, branch):
        return self.pr if self.pr and self.pr.get("state") == "open" else None

    def get_pr(self, number):
        return self.pr

    def create_draft(self, title, head, base, body):
        self.writes.append(("create", title, head, base))
        self.pr = {"number": 7, "state": "open", "draft": True, "html_url": "https://x/7",
                   "head": {"sha": SHA}}
        return self.pr

    def mark_ready(self, number):
        self.writes.append(("ready", number))
        self.pr = dict(self.pr, draft=False)

    def merge(self, number, head_sha):
        self.writes.append(("merge", number, head_sha))
        return {"sha": "fffffff"}

    def comment(self, number, body):
        self.writes.append(("comment", number, body))

    def close(self, number):
        self.writes.append(("close", number))
        self.pr = dict(self.pr, state="closed")


def git_in(cwd: Path, *args: str) -> str:
    env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@example.invalid",
               GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@example.invalid")
    return subprocess.run(["git", *args], cwd=cwd, env=env, check=True,
                          capture_output=True, text=True).stdout.strip()


class StoreTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.common = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def test_round_trip_and_file_name_without_slashes(self):
        record = store.new_record("agent/topic-x", "master", SHA)
        path = store.save(self.common, record)
        self.assertEqual(path.name, "agent__topic-x.json")
        self.assertEqual(store.load(self.common, "agent/topic-x"), record)
        self.assertFalse(list(path.parent.glob("*.tmp")), "no temporary file is left behind")

    def test_missing_record_is_none_and_unknown_schema_is_refused(self):
        self.assertIsNone(store.load(self.common, "agent/none"))
        path = store.record_path(self.common, "agent/old")
        path.parent.mkdir(parents=True)
        path.write_text(json.dumps({"schema": 99}), encoding="utf-8")
        with self.assertRaises(ValueError):
            store.load(self.common, "agent/old")

    def test_latest_gate_matches_mode_and_exact_sha(self):
        record = store.new_record("agent/t", "master", SHA)
        record["gates"] = [{"mode": "merge", "sha": SHA, "passed": False},
                           {"mode": "merge", "sha": SHA, "passed": True},
                           {"mode": "commit", "sha": SHA, "passed": True}]
        self.assertTrue(store.latest_gate(record, "merge", SHA)["passed"])
        self.assertIsNone(store.latest_gate(record, "merge", "f" * 40))


class GateRuleTests(unittest.TestCase):
    def test_parse_reads_summary_and_module_lines(self):
        summary = gate.parse_log(PASS_LOG)
        self.assertTrue(summary.passed)
        self.assertEqual(summary.failed, 0)
        self.assertEqual(summary.skipped_modules, ["45-deny"])
        self.assertEqual(summary.sha, "0123456789ab")

    def test_parse_uses_the_last_summary_of_a_log(self):
        text = summary_line(False, 2, 0, "aaaaaaaa") + summary_line(True, 0, 0, SHA)
        self.assertTrue(gate.parse_log(text).passed)

    def test_no_summary_means_no_result(self):
        self.assertIsNone(gate.parse_log("[10:00:00] STEP cargo test\n"))

    def test_a_pass_counts_only_for_the_exact_commit_with_exit_zero(self):
        ok = gate.parse_log(PASS_LOG)
        self.assertTrue(gate.judge(0, ok, SHA))
        self.assertFalse(gate.judge(1, ok, SHA), "a non-zero exit never counts")
        self.assertFalse(gate.judge(0, ok, "f" * 40), "another commit never counts")
        self.assertFalse(gate.judge(0, None, SHA), "a run without a summary never counts")

    def test_a_failed_module_or_a_FAILED_summary_never_counts(self):
        failed = gate.parse_log(summary_line(False, 1, 0, SHA) + "FAIL   60-test   1 s\n")
        self.assertFalse(gate.judge(0, failed, SHA))
        self.assertEqual(failed.failed_modules, ["60-test"])

    def test_merge_gate_is_change_based_and_strict_and_the_commit_tier_is_not_fast(self):
        merge = gate.gate_command("merge")
        self.assertEqual(merge[0], sys.executable, "the same Python on every OS")
        self.assertEqual(merge[1], "scripts/local_ci.py")
        self.assertEqual(merge[2:], ["--changed", "--strict"])
        self.assertEqual(gate.gate_command("commit")[2:], ["--changed", "--tier", "commit"])
        self.assertNotIn("--fast", gate.gate_command("commit"))

    def test_unknown_mode_is_refused(self):
        with self.assertRaises(gate.GateError):
            gate.run_gate(ROOT, SHA, "medium", ROOT / "x.lock", ROOT / "x")


class PolicyTests(unittest.TestCase):
    def test_attribution_is_found_in_commits_and_bodies(self):
        self.assertIn("a Co-Authored-By trailer",
                      policy.attribution_problems("fix\n\nCo-Authored-By: Someone <x@y>"))
        self.assertIn("a 'Generated with' footer",
                      policy.attribution_problems("Generated with [Claude Code]"))
        self.assertIn("a model name", policy.attribution_problems("Built by Claude Haiku 5.5"))
        self.assertIn("a model name", policy.attribution_problems("model claude-sonnet-5-6"))
        self.assertEqual(policy.attribution_problems("docs(board): close items (M-0001)"), [])

    def test_branch_and_base_rules(self):
        self.assertEqual(policy.branch_problems("agent/topic"), [])
        self.assertTrue(policy.branch_problems("feature/x"))
        self.assertTrue(policy.branch_problems(""))
        self.assertEqual(policy.base_problems("master"), [])
        self.assertTrue(policy.base_problems("main"))

    def test_commit_problems_name_the_commit(self):
        problems = policy.commit_problems(["ok subject", "x\n\nCo-Authored-By: a <b@c>"])
        self.assertEqual(len(problems), 1)
        self.assertIn("commit 2", problems[0])

    def test_push_problems(self):
        self.assertEqual(policy.push_problems(SHA, SHA), [])
        self.assertTrue(policy.push_problems(SHA, None))
        self.assertTrue(policy.push_problems(SHA, "f" * 40))

    def test_merge_needs_a_passing_full_gate_on_this_head_with_skips_named(self):
        record = store.new_record("agent/t", "master", SHA)
        self.assertTrue(policy.merge_problems(record, SHA, []), "no gate yet")
        record["gates"].append({"mode": "merge", "sha": SHA, "passed": False,
                                "summary": "x", "skipped_modules": []})
        self.assertTrue(policy.merge_problems(record, SHA, []), "a failed gate blocks")
        record["gates"].append({"mode": "merge", "sha": SHA, "passed": True,
                                "summary": "x", "skipped_modules": ["45-deny"]})
        self.assertTrue(policy.merge_problems(record, SHA, []), "an unnamed skip blocks")
        self.assertEqual(policy.merge_problems(record, SHA, ["45-deny"]), [])

    def test_confirm_must_name_the_head(self):
        self.assertTrue(policy.confirm_problems(None, SHA))
        self.assertTrue(policy.confirm_problems("abc", SHA), "too short to be a real check")
        self.assertTrue(policy.confirm_problems("ffffffff", SHA))
        self.assertEqual(policy.confirm_problems(SHA[:12], SHA), [])

    def test_pull_request_must_be_open_on_this_head_and_ready_to_merge(self):
        pr = {"number": 3, "state": "open", "draft": True, "head": {"sha": SHA}}
        self.assertEqual(policy.pr_problems(pr, SHA, must_be_ready=False), [])
        self.assertTrue(policy.pr_problems(pr, SHA, must_be_ready=True), "a draft is not merged")
        self.assertTrue(policy.pr_problems(pr, "f" * 40, must_be_ready=False), "wrong head")
        closed = dict(pr, state="closed")
        self.assertTrue(policy.pr_problems(closed, SHA, must_be_ready=False))


class GitHubAdapterTests(unittest.TestCase):
    def make(self, responses=None, dry_run=False):
        calls = []

        def runner(argv, stdin):
            calls.append((argv, stdin))
            return 0, json.dumps((responses or {}).get("out", {})), ""

        return GitHub("owner", "repo", dry_run=dry_run, runner=runner), calls

    def test_only_gh_api_is_called_and_json_goes_over_stdin(self):
        client, calls = self.make()
        client.create_draft("title", "agent/t", "master", "body")
        argv, stdin = calls[0]
        self.assertEqual(argv[:4], ["gh", "api", "-X", "POST"])
        self.assertNotIn("pr", argv, "gh pr is refused in this environment")
        self.assertEqual(argv[-2:], ["--input", "-"])
        self.assertEqual(json.loads(stdin)["draft"], True)

    def test_dry_run_records_writes_and_sends_none(self):
        client, calls = self.make(dry_run=True)
        client.merge(4, SHA)
        client.get_pr(4)  # reads still run
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0][0][3], "GET")
        self.assertEqual(client.planned_writes[0]["method"], "PUT")
        self.assertEqual(client.planned_writes[0]["body"], {"merge_method": "merge", "sha": SHA})

    def test_comment_gets_the_footer_once(self):
        client, calls = self.make(dry_run=True)
        client.comment(5, "closed" + FOOTER)
        client.comment(5, "closed")
        self.assertEqual(client.planned_writes[0]["body"]["body"], "closed" + FOOTER)
        self.assertEqual(client.planned_writes[1]["body"]["body"], "closed" + FOOTER)

    def test_open_pr_lookup_encodes_the_head_branch(self):
        client, calls = self.make({"out": []})
        self.assertIsNone(client.find_open_pr("agent/a b"))
        self.assertIn("head=owner%3Aagent%2Fa+b", " ".join(calls[0][0]))

    def test_failed_call_raises(self):
        def runner(argv, stdin):
            return 1, "", "HTTP 404"
        with self.assertRaises(GitHubError):
            GitHub("o", "r", runner=runner).get_pr(1)


class RemoteSlugTests(unittest.TestCase):
    def test_owner_and_repo_from_every_remote_form(self):
        cases = {
            "https://github.com/louisgoodnews/opts.git": ("louisgoodnews", "opts"),
            "git@github.com:louisgoodnews/opts.git": ("louisgoodnews", "opts"),
            "/srv/git/owner/repo.git": ("owner", "repo"),
            "C:/repos/owner/repo.git": ("owner", "repo"),
            # Windows paths use backslashes; this is the form that failed on windows-latest.
            "C:\\repos\\owner\\repo.git": ("owner", "repo"),
            "C:\\Users\\runneradmin\\.local\\share\\opts\\origin.git": ("opts", "origin"),
        }
        for url, expected in cases.items():
            with self.subTest(url=url):
                self.assertEqual(git.slug_from_url(url), expected)

    def test_a_url_without_two_segments_has_no_slug(self):
        self.assertIsNone(git.slug_from_url("origin"))


class LockTests(unittest.TestCase):
    def test_build_lock_is_taken_and_released_and_the_file_is_kept(self):
        from prflow.lock import build_lock

        with tempfile.TemporaryDirectory(dir=_SCRATCH) as folder:
            lock_file = Path(folder) / "sub" / "build.lock"
            with build_lock(lock_file):
                self.assertTrue(lock_file.exists())
            with build_lock(lock_file):  # re-acquired after release
                pass


class RepoTestCase(unittest.TestCase):
    """A real repository with a bare origin, a pushed agent branch, and a fake GitHub."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        base = Path(self.tmp.name)
        self.origin = base / "origin.git"
        self.repo = base / "repo"
        subprocess.run(["git", "init", "-q", "--bare", str(self.origin)], check=True)
        self.repo.mkdir()
        git_in(self.repo, "init", "-q", "-b", "master")
        git_in(self.repo, "remote", "add", "origin", str(self.origin))
        (self.repo / "a.txt").write_text("one\n", encoding="utf-8")
        git_in(self.repo, "add", "a.txt")
        git_in(self.repo, "commit", "-q", "-m", "docs(x): base")
        git_in(self.repo, "push", "-q", "origin", "master")
        git_in(self.repo, "checkout", "-q", "-b", "agent/topic")
        (self.repo / "a.txt").write_text("two\n", encoding="utf-8")
        git_in(self.repo, "commit", "-qam", "docs(x): change (M-0001)")
        git_in(self.repo, "push", "-q", "origin", "agent/topic")
        self.common = git.common_dir(self.repo)
        self.gh = FakeGitHub()
        self.ctx = lifecycle.Context(
            cwd=self.repo, branch="agent/topic", github=self.gh,
            lock_file=self.common / "prflow" / "build.lock",
            log_dir=self.common / "prflow" / "gates",
        )

    def tearDown(self):
        self.tmp.cleanup()


class LifecycleTests(RepoTestCase):
    def test_open_refuses_an_attributed_body_and_writes_nothing(self):
        with self.assertRaises(lifecycle.Refused) as refused:
            lifecycle.open_pr(self.ctx, "title", "Generated with [Claude Code]")
        self.assertTrue(any("Generated with" in p for p in refused.exception.problems))
        self.assertEqual(self.gh.writes, [])

    def test_open_creates_a_draft_and_records_it(self):
        record = lifecycle.open_pr(self.ctx, "docs: change", "Explains the change.")
        self.assertEqual(record["state"], "draft")
        self.assertEqual(record["number"], 7)
        self.assertEqual(self.gh.writes[0][0], "create")
        self.assertEqual(store.load(self.common, "agent/topic")["state"], "draft")

    def test_open_refuses_when_the_branch_is_not_pushed(self):
        git_in(self.repo, "push", "-q", "origin", "--delete", "agent/topic")
        with self.assertRaises(lifecycle.Refused) as refused:
            lifecycle.open_pr(self.ctx, "t", "b")
        self.assertTrue(any("not on origin" in p for p in refused.exception.problems))

    def test_merge_refuses_without_confirm_and_without_a_full_gate(self):
        lifecycle.open_pr(self.ctx, "t", "b")
        self.gh.pr = dict(self.gh.pr, draft=False)
        with self.assertRaises(lifecycle.Refused) as refused:
            lifecycle.merge(self.ctx, None, [])
        self.assertTrue(any("--confirm" in p for p in refused.exception.problems))
        self.assertNotIn("merge", [w[0] for w in self.gh.writes])

    def test_merge_refuses_a_draft(self):
        lifecycle.open_pr(self.ctx, "t", "b")
        head = git.head_sha(self.repo)
        with self.assertRaises(lifecycle.Refused) as refused:
            lifecycle.merge(self.ctx, head[:12], [])
        self.assertTrue(any("draft" in p for p in refused.exception.problems))

    def test_reject_needs_a_reason_and_records_it(self):
        lifecycle.open_pr(self.ctx, "t", "b")
        with self.assertRaises(lifecycle.Refused):
            lifecycle.reject(self.ctx, "  ")
        record = lifecycle.reject(self.ctx, "Breaks the parser; see the merge gate log.")
        self.assertEqual(record["state"], "rejected")
        self.assertEqual(record["rejected_reason"], "Breaks the parser; see the merge gate log.")
        kinds = [w[0] for w in self.gh.writes]
        self.assertEqual(kinds[-2:], ["comment", "close"])

    def test_status_without_a_record_is_none(self):
        self.assertEqual(lifecycle.status(self.ctx)["state"], "none")

    def test_gate_refuses_a_dirty_tree_and_a_wrong_head(self):
        head = git.head_sha(self.repo)
        (self.repo / "a.txt").write_text("dirty\n", encoding="utf-8")
        with self.assertRaises(gate.GateError):
            gate.run_gate(self.repo, head, "commit", self.common / "l", self.common / "g")
        git_in(self.repo, "checkout", "-q", "--", "a.txt")
        with self.assertRaises(gate.GateError):
            gate.run_gate(self.repo, "f" * 40, "commit", self.common / "l", self.common / "g")

    def test_cli_list_and_status_exit_zero_on_an_empty_repository(self):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = cli.main(["--path", str(self.repo), "list"])
        self.assertEqual(code, 0)
        self.assertIn("no pull request records", out.getvalue())

    def test_cli_refused_exits_one_and_lists_problems(self):
        err = io.StringIO()
        with redirect_stderr(err):
            code = cli.main(["--path", str(self.repo), "--branch", "main", "open",
                             "--title", "t", "--body-file", str(self.repo / "a.txt")])
        self.assertEqual(code, 1, f"expected a refusal, stderr was: {err.getvalue()!r}")
        self.assertIn("agent/", err.getvalue())


if __name__ == "__main__":
    unittest.main(verbosity=2)
