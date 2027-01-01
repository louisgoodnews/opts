#!/usr/bin/env python3
"""Tests of the build queue (OPTS-334, scripts/queue/queue.py): entries from a commit, the open count and
the threshold, the batch plan, and the assignment of compiler errors to entries.
Fixture repositories live in a scratch folder under the home directory, never in the system temp dir.
Run: python3 scripts/test_queue.py"""
import contextlib
import importlib.util
import io
import subprocess
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)
_SPEC = importlib.util.spec_from_file_location("queue_tool", ROOT / "scripts" / "queue" / "queue.py")
Q = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(Q)  # loaded by path: the folder name `queue` must not shadow the standard library

NOW = datetime(2027, 1, 1, 12, 0, 0, tzinfo=timezone.utc)
CARGO_OUTPUT = """\
error[E0308]: mismatched types
  --> crates/opts-a/src/lib.rs:10:5
   |
10 |     5
   |     ^ expected `String`

warning: unused variable: `x`
 --> crates/opts-c/src/lib.rs:3:9

error[E0432]: unresolved import `foo`
  --> crates/opts-b/src/main.rs:1:5
   |
1  | use foo;

error[E0599]: no method named `bar`
   = note: no location here

error[E0433]: failed to resolve
  --> crates/opts-z/src/lib.rs:4:1

error: could not compile `opts-b` (lib) due to 4 previous errors
"""


class Repo(unittest.TestCase):
    """A fresh git repository in a scratch folder; `commit` adds files and commits them."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.git("init", "-q", "-b", "master")
        self.git("config", "user.name", "Queue Test")
        self.git("config", "user.email", "queue-test@example.invalid")
        self.git("config", "commit.gpgsign", "false")

    def git(self, *args: str) -> str:
        done = subprocess.run(["git", *args], cwd=self.root, capture_output=True, encoding="utf-8", check=True)
        return done.stdout

    def commit(self, files: dict[str, str], message: str) -> str:
        for path, text in files.items():
            target = self.root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)
        return self.git("rev-parse", "HEAD").strip()

    def main(self, *args: str) -> tuple[int, str]:
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = Q.main(list(args), root=self.root)
        return code, out.getvalue()


class Entries(Repo):
    def test_a_code_commit_gets_an_entry_with_its_fields(self):
        self.commit({"README.md": "start\n"}, "docs: start")
        sha = self.commit({"crates/opts-a/src/lib.rs": "pub fn a() {}\n", "scripts/tool.py": "print(1)\n"},
                          "feat(a): add a (OPTS-334) (M-0000)")
        path = Q.add(self.root, "HEAD", now=NOW)
        self.assertEqual(path.name, f"20270101T120000Z-{sha[:8]}.md")
        entry = Q.parse_entry(path.read_text(encoding="utf-8"))
        self.assertEqual(entry["commit"], sha)
        self.assertEqual(entry["branch"], "master")
        self.assertEqual(entry["tickets"], ["OPTS-334"])
        self.assertEqual(entry["crates"], ["opts-a"])
        self.assertEqual(entry["files"], ["crates/opts-a/src/lib.rs", "scripts/tool.py"])
        self.assertEqual(entry["workspace"], "no")

    def test_a_markdown_only_commit_gets_no_entry(self):
        self.commit({"README.md": "start\n"}, "docs: start")
        self.commit({"docs/notes.md": "text\n"}, "docs: notes (OPTS-334)")
        self.assertIsNone(Q.add(self.root, "HEAD", now=NOW))
        self.assertEqual(Q.load_entries(self.root), {})

    def test_force_records_a_markdown_commit_that_a_build_reads(self):
        self.commit({"README.md": "start\n"}, "docs: start")
        self.commit({"docs/src/reference/settings.md": "text\n"}, "docs: settings")
        self.assertIsNotNone(Q.add(self.root, "HEAD", force=True, now=NOW))

    def test_adding_the_same_commit_twice_writes_one_entry(self):
        self.commit({"README.md": "start\n"}, "docs: start")
        self.commit({"crates/opts-a/src/lib.rs": "x\n"}, "feat(a): x (M-0000)")
        first = Q.add(self.root, "HEAD", now=NOW)
        second = Q.add(self.root, "HEAD", now=datetime(2027, 1, 2, tzinfo=timezone.utc))
        self.assertEqual(first, second)
        self.assertEqual(len(list((self.root / "docs/queue/entries").glob("*.md"))), 1)


class Counting(Repo):
    def write_entries(self, count: int) -> None:
        folder = self.root / "docs/queue/entries"
        folder.mkdir(parents=True, exist_ok=True)
        start = len(list(folder.glob("*.md")))
        for i in range(start, start + count):
            (folder / f"20270101T000000Z-{i:08x}.md").write_text(f"# Queue entry {i}\n\n- crates: none\n",
                                                                 encoding="utf-8")

    def test_threshold_is_250(self):
        self.assertEqual(Q.THRESHOLD, 250)

    def test_count_and_due_start_at_the_threshold(self):
        self.write_entries(249)
        self.assertEqual(self.main("count"), (0, "249\n"))
        self.assertEqual(self.main("due")[0], 1)
        self.write_entries(1)
        self.assertEqual(self.main("count"), (0, "250\n"))
        self.assertEqual(self.main("due")[0], 0)

    def test_sealed_entries_are_not_counted_again(self):
        self.write_entries(250)
        self.assertEqual(self.main("seal", "first-batch")[0], 0)
        self.assertEqual(self.main("count"), (0, "0\n"))
        self.assertEqual(self.main("due")[0], 1)
        self.write_entries(3)
        self.assertEqual(self.main("count"), (0, "3\n"))


class Plan(Repo):
    def setUp(self):
        super().setUp()
        self.commit({"README.md": "start\n"}, "docs: start")
        self.commit({
            "crates/opts-a/Cargo.toml": '[package]\nname = "opts-a"\nversion = "0.1.0"\n',
            "crates/opts-b/Cargo.toml": '[package]\nname = "opts-b"\nversion = "0.1.0"\n'
                                        '[dependencies]\nopts-a = { path = "../opts-a" }\n',
            "crates/opts-c/Cargo.toml": '[package]\nname = "opts-c"\nversion = "0.1.0"\n',
        }, "chore: manifests")

    def test_plan_names_the_changed_crate_and_its_dependents_and_runs_no_cargo(self):
        self.commit({"crates/opts-a/src/lib.rs": "pub fn a() {}\n"}, "feat(a): a (OPTS-334) (M-0000)")
        Q.add(self.root, "HEAD", now=NOW)
        code, out = self.main("batch")
        self.assertEqual(code, 0)
        self.assertIn("1 open entries", out)
        self.assertIn("python3 scripts/locked.py cargo check -p opts-a -p opts-b", out)
        self.assertIn("cargo test -p opts-a -p opts-b --no-fail-fast", out)
        self.assertNotIn("opts-c", out)

    def test_a_scripts_only_queue_needs_no_cargo(self):
        self.commit({"scripts/tool.py": "print(1)\n"}, "chore: tool (M-0000)")
        Q.add(self.root, "HEAD", now=NOW)
        self.assertIn("no cargo batch is needed", self.main("batch")[1])

    def test_a_root_manifest_change_runs_the_whole_workspace(self):
        self.commit({"Cargo.lock": "# lock\n"}, "chore: lock (M-0000)")
        Q.add(self.root, "HEAD", now=NOW)
        self.assertIn("cargo check --workspace", self.main("batch")[1])

    def test_an_empty_queue_has_no_batch(self):
        self.assertIn("no open entries", self.main("batch")[1])


class Explain(Repo):
    ENTRIES = {
        "e1.md": {"short": "aaaaaaaa", "branch": "agent/x", "tickets": ["OPTS-1"],
                  "crates": ["opts-a"], "files": ["crates/opts-a/src/lib.rs"]},
        "e2.md": {"short": "bbbbbbbb", "branch": "agent/y", "tickets": [],
                  "crates": ["opts-a"], "files": ["crates/opts-a/src/other.rs"]},
        "e3.md": {"short": "cccccccc", "branch": "agent/z", "tickets": ["OPTS-3"],
                  "crates": ["opts-b"], "files": ["crates/opts-b/src/lib.rs"]},
    }

    def test_blocks_keep_errors_and_drop_warnings_and_summaries(self):
        self.assertEqual([m for m, _ in Q.blocks(CARGO_OUTPUT)],
                         ["mismatched types", "unresolved import `foo`", "no method named `bar`",
                          "failed to resolve"])

    def test_an_error_goes_to_the_entry_that_touched_its_file_else_its_crate(self):
        owned, unowned = Q.assign(CARGO_OUTPUT, self.ENTRIES)
        self.assertEqual(owned["e1.md"], ["mismatched types at crates/opts-a/src/lib.rs"])
        self.assertEqual(owned["e3.md"], ["unresolved import `foo` at crates/opts-b/src/main.rs"])
        self.assertNotIn("e2.md", owned)
        self.assertEqual(unowned, ["no method named `bar` (no file path)",
                                   "failed to resolve at crates/opts-z/src/lib.rs"])

    def test_explain_prints_the_entries_and_the_unowned_errors(self):
        self.commit({"README.md": "start\n"}, "docs: start")
        text = Q.explain(self.root, CARGO_OUTPUT)  # no entry files yet: every error is unowned
        self.assertIn("errors that belong to no entry: 4", text)
        for name, entry in self.ENTRIES.items():
            folder = self.root / "docs/queue/entries"
            folder.mkdir(parents=True, exist_ok=True)
            lines = [f"- commit: {entry['short']}", f"- short: {entry['short']}", f"- branch: {entry['branch']}",
                     f"- tickets: {', '.join(entry['tickets']) or 'none'}",
                     f"- crates: {', '.join(entry['crates'])}", "- files:", *[f"  - {f}" for f in entry["files"]]]
            (folder / f"20270101T000000Z-{name}").write_text("\n".join(lines) + "\n", encoding="utf-8")
        text = Q.explain(self.root, CARGO_OUTPUT)
        self.assertIn("entry 20270101T000000Z-e1.md (commit aaaaaaaa, agent/x, tickets OPTS-1)", text)
        self.assertIn("errors that belong to no entry: 2", text)


if __name__ == "__main__":
    unittest.main()
