#!/usr/bin/env python3
"""Tests of `local_ci.py`: exit codes, skips, selection and logs, with small fake modules; the check
for other operating systems; and that the real modules cover the commands of the GitHub workflows.
Run: python3 scripts/test_local_ci.py"""
import os
import re
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)
CHECKS = ROOT / "scripts" / "ci" / "checks"
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import changed  # noqa: E402
import crosstools  # noqa: E402
import evidence  # noqa: E402
import runner  # noqa: E402
import selection  # noqa: E402

MODULE = """# desc: fake
# group: {group}
# mirrors: local only
import os, sys
sys.path.insert(0, {lib!r})
import cilib as ci
OK, BAD = ["python3", "-c", ""], ["python3", "-c", "raise SystemExit(1)"]
{body}
ci.done()
"""
# Workflow commands that prepare the CI machine or need another platform; the README names the gaps.
NOT_MIRRORED = ("apt-get", "rustup", "set -o", "cargo test --workspace --no-fail-fast", "cargo test -p",
                "cargo check -p")


class Fixture(unittest.TestCase):
    """Fake check modules in a temporary folder; `run_ci` runs the real runner on them."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(tmp.cleanup)
        self.checks, self.logs = Path(tmp.name) / "checks", Path(tmp.name) / "logs"
        self.checks.mkdir()

    def add(self, name, body, group="fast"):
        (self.checks / f"{name}.py").write_text(
            MODULE.format(group=group, lib=str(ROOT / "scripts" / "ci"), body=body), encoding="utf-8")

    def env(self):
        lock = Path(self.logs.parent) / "build.lock"  # never the repository's own build lock
        # The gate sets OPTS_BUILD_LOCK_HELD for its own children; a test must not inherit it.
        env = {k: v for k, v in os.environ.items() if k != "OPTS_BUILD_LOCK_HELD"}
        return {**env, "CI_CHECKS_DIR": str(self.checks), "CI_LOG_ROOT": str(self.logs),
                "OPTS_BUILD_LOCK": str(lock)}

    def run_ci(self, *args):
        done = subprocess.run([sys.executable, str(ROOT / "scripts" / "local_ci.py"), *args],
                              capture_output=True, encoding="utf-8", env=self.env(), check=False)
        return done.returncode, done.stdout + done.stderr

    def latest_run(self):
        return Path((self.logs / "latest").read_text(encoding="utf-8").strip())


class Runner(Fixture):
    def test_a_closed_console_does_not_stop_the_run_and_the_summary_is_written(self):
        self.add("10-a", 'import time\nfor i in range(60):\n    print("line", i, flush=True)\n    time.sleep(0.02)')
        process = subprocess.Popen([sys.executable, str(ROOT / "scripts" / "local_ci.py")], stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, env=self.env())
        process.stdout.readline()  # the run has started and printed to the console
        process.stdout.close()     # the console is closed: every later write to it fails
        process.wait(timeout=120)
        run = self.latest_run()
        self.assertIn("Local CI PASSED", (run / "summary.txt").read_text(encoding="utf-8"))
        self.assertIn("line 59", (run / "10-a.log").read_text(encoding="utf-8"))

    def test_all_pass(self):
        self.add("10-a", 'ci.step("one", OK)')
        code, out = self.run_ci()
        self.assertEqual(code, 0, out)
        self.assertIn("Local CI PASSED", out)

    def test_a_failure_fails_the_run_and_the_rest_still_runs(self):
        self.add("10-a", 'ci.step("bad", BAD)\nci.step("after", ["python3", "-c", "print(42)"])\nprint("step-two-ran")')
        self.add("20-b", 'print("module-two-ran")')
        code, out = self.run_ci()
        self.assertEqual(code, 1, out)
        self.assertIn("FAIL bad (exit 1", out)
        self.assertIn("step-two-ran", out)
        self.assertIn("module-two-ran", out)

    def test_a_module_that_crashes_is_a_failure(self):
        self.add("10-a", "sys.exit(3)")
        self.assertEqual(self.run_ci()[0], 1)

    def test_fail_fast_names_what_did_not_run(self):
        self.add("10-a", 'ci.step("bad", BAD)')
        self.add("20-b", 'ci.step("good", OK)')
        code, out = self.run_ci("--fail-fast")
        self.assertEqual(code, 1)
        self.assertIn("not run: 20-b", out)

    def test_missing_tool_is_reported_as_skipped_and_fails_only_with_strict(self):
        self.add("10-a", 'ci.need("no-such-tool-opts", "install it")')
        code, out = self.run_ci()
        self.assertEqual(code, 0, out)
        self.assertIn("1 module(s) skipped", out)
        self.assertEqual(self.run_ci("--strict")[0], 1)

    def test_groups_only_and_skip(self):
        for name, group in (("10-a", "fast"), ("20-b", "build"), ("30-c", "extra")):
            self.add(name, f'print("ran-{name}")', group)
        for args, want in (((), "ab"), (("--fast",), "a"), (("--all",), "abc"),
                           (("--only", "c"), "c"), (("--skip", "20-b"), "a")):
            _, out = self.run_ci(*args)
            ran = "".join(re.findall(r"ran-\d+-(\w)", out))  # parallel output is prefixed: "10-a | ran-10-a"
            self.assertEqual(sorted(ran), sorted(want), args)  # strands: the order is not fixed

    def test_os_adds_its_group_and_names_the_targets(self):
        self.add("10-a", 'print("ran-a")')
        self.add("65-o", 'print("targets", os.environ.get("CI_OS_TARGETS"))', "os")
        code, out = self.run_ci("--fast", "--os", "windows,x86_64-unknown-freebsd,windows")
        self.assertEqual(code, 0, out)
        self.assertIn("ran-a", out)
        self.assertIn("targets x86_64-pc-windows-msvc,x86_64-unknown-freebsd\n", out)
        self.assertNotIn("targets", self.run_ci()[1])
        self.assertEqual(self.run_ci("--os", "beos")[0], 2)

    def test_unknown_name_or_empty_selection_is_an_error_not_a_pass(self):
        self.add("10-a", 'ci.step("one", OK)')
        for args in (("--only", "clipy"), ("--skip", "nope"), ("--skip", "a"), ("--only",), ("--what",)):
            self.assertEqual(self.run_ci(*args)[0], 2, args)

    def test_logs_hold_the_command_and_the_summary(self):
        self.add("10-a", 'ci.step("one", ["python3", "-c", "print(6 * 7)"])')
        self.run_ci()
        run = Path((self.logs / "latest").read_text(encoding="utf-8").strip())
        log = (run / "10-a.log").read_text(encoding="utf-8")
        self.assertIn("print(6 * 7)", log)
        self.assertRegex(log, r"(?m)^42$")
        self.assertIn("Local CI PASSED", (run / "summary.txt").read_text(encoding="utf-8"))

    def test_tests_skipped_inside_a_module_are_named_and_change_no_exit_code(self):
        # OPTS-244: a unittest file that skips tests passes, but the summary must show the skips.
        child = self.checks.parent / "test_fake.py"
        child.write_text("import unittest\n"
                         "class T(unittest.TestCase):\n"
                         "    @unittest.skip('no device')\n"
                         "    def test_a(self): pass\n"
                         "    @unittest.skip('no device')\n"
                         "    def test_b(self): pass\n"
                         "    def test_c(self): pass\n"
                         "if __name__ == '__main__':\n"
                         "    unittest.main()\n", encoding="utf-8")
        self.add("30-s", f'ci.step("test_fake.py", ["python3", {str(child)!r}])')
        code, out = self.run_ci()
        self.assertEqual(code, 0, out)
        self.assertIn("30-s: 2 test(s) skipped inside the module (test_fake 2)", out)
        self.assertEqual(self.run_ci("--strict")[0], 0)  # the skips name what was not checked; they fail nothing
        self.assertRegex(out, r"(?m)^Local CI PASSED in \S+ s: 0 failed, 0 skipped, commit [0-9a-f]{8}$")


HOLDER = """
import pathlib, sys, time
sys.path.insert(0, {lib!r})
from prflow.lock import build_lock
with build_lock(pathlib.Path(sys.argv[1])):
    print("held", flush=True)
    time.sleep(2)
    pathlib.Path(sys.argv[2]).write_text("released", encoding="utf-8")
"""


class BuildLock(Fixture):
    """The runner takes the build lock for the modules that build, whoever started it (OPTS-229)."""

    def start_holder(self):
        marker = Path(self.logs.parent) / "released"
        code = HOLDER.format(lib=str(ROOT / "scripts"))
        holder = subprocess.Popen([sys.executable, "-c", code, str(Path(self.logs.parent) / "build.lock"),
                                   str(marker)], stdout=subprocess.PIPE, text=True, encoding="utf-8")
        self.assertEqual(holder.stdout.readline().strip(), "held")
        self.addCleanup(holder.stdout.close)
        self.addCleanup(holder.wait)
        return holder, marker

    def test_a_build_module_waits_for_the_lock_held_by_another_process(self):
        holder, marker = self.start_holder()
        self.add("20-build", f'print("released-first", os.path.exists({str(marker)!r}))', "build")
        code, out = self.run_ci()
        holder.wait(timeout=60)
        self.assertEqual(code, 0, out)
        self.assertIn("released-first True", out)

    def test_a_run_started_by_a_lock_holder_does_not_wait_for_it(self):
        holder, _ = self.start_holder()
        self.add("20-build", 'print("ran-build")', "build")
        done = subprocess.run([sys.executable, str(ROOT / "scripts" / "local_ci.py")], capture_output=True,
                              encoding="utf-8", env={**self.env(), "OPTS_BUILD_LOCK_HELD": "1"},
                              timeout=60, check=False)
        self.assertIn("ran-build", done.stdout, done.stdout + done.stderr)
        holder.wait(timeout=60)


class CrossTools(unittest.TestCase):
    """The stand-ins are started as programs, as the build scripts of the dependencies do."""

    def test_stand_ins_answer_and_write_the_files_the_real_tools_would(self):
        env = crosstools.environment("aarch64-apple-darwin")
        cc, ar, pkg = (env[f"{k}_aarch64_apple_darwin"] for k in ("CC", "AR", "PKG_CONFIG"))
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            def written(name, *command):
                subprocess.run(command, check=True, capture_output=True)
                return (Path(tmp) / name).is_file()
            self.assertTrue(written("a.o", cc, "-c", "x.c", "-o", str(Path(tmp) / "a.o")))
            self.assertTrue(written("b.o", cc, f"-Fo{Path(tmp) / 'b.o'}", "-c", "x.c"))
            self.assertTrue(written("c.a", ar, "cq", str(Path(tmp) / "c.a"), "a.o"))
            self.assertTrue(written("d.lib", ar, f"-out:{Path(tmp) / 'd.lib'}", "a.o"))
        asked = subprocess.run([cc, "-E", "x.c"], check=True, capture_output=True, text=True).stdout
        self.assertIn('"clang"', asked)
        self.assertEqual(subprocess.run([pkg, "--libs", "alsa >= 1.2"], check=False).returncode, 0)

    def test_only_the_other_system_gets_stand_ins(self):
        keys = set(crosstools.environment("x86_64-pc-windows-msvc"))
        self.assertEqual({k for k in keys if "x86_64_pc_windows_msvc" not in k}, {"PKG_CONFIG_ALLOW_CROSS"})


class OtherOsWithoutTools(unittest.TestCase):
    """The real module 65-other-os.py with an empty PATH (no cargo, no rustup): a system named with
    `--os` fails the module, without `--os` the module still skips (OPTS-198)."""

    def run_module(self, asked):
        with tempfile.TemporaryDirectory(dir=_SCRATCH) as tmp:
            env = {**os.environ, "PATH": tmp}
            env.pop("CI_OS_TARGETS", None)
            if asked:
                env["CI_OS_TARGETS"] = asked
            done = subprocess.run([sys.executable, str(CHECKS / "65-other-os.py")], env=env, cwd=tmp,
                                  capture_output=True, encoding="utf-8", errors="replace", check=False)
        return done.returncode, done.stdout + done.stderr

    def test_a_named_system_fails_when_cargo_is_missing(self):
        code, out = self.run_module("x86_64-pc-windows-msvc")
        self.assertEqual(code, 1, out)
        self.assertIn("cargo is not installed. Install: https://rustup.rs", out)
        self.assertIn("RESULT fail:", out)

    def test_without_os_the_module_still_skips(self):
        code, out = self.run_module(None)
        self.assertEqual(code, 77, out)
        self.assertIn("cargo is not installed", out)


class RealModules(unittest.TestCase):
    def test_every_module_has_its_header_and_a_readme_row(self):
        readme = (CHECKS.parent / "README.md").read_text(encoding="utf-8")
        for path in CHECKS.glob("*.py"):
            text = path.read_text(encoding="utf-8")
            self.assertRegex(text, r"(?m)^# desc: \S", path.name)
            self.assertRegex(text, r"(?m)^# mirrors: \S", path.name)
            self.assertTrue(text.rstrip().endswith("ci.done()"), path.name)
            group = re.search(r"(?m)^# group: (fast|build|os|extra)$", text)
            self.assertIsNotNone(group, path.name)
            self.assertIn(f"| `{path.stem}` | {group.group(1)} |", readme)

    def test_every_workflow_command_has_a_module(self):
        modules = "\n".join(p.read_text(encoding="utf-8") for p in CHECKS.glob("*.py"))
        self.assertIn('glob("test_*.py")', modules)
        found = 0
        for workflow in (ROOT / ".github" / "workflows").glob("*.yml"):
            for line in workflow.read_text(encoding="utf-8").splitlines():
                match = re.search(r"(?:^|run: |\s)((?:cargo|python3|mdbook) [^|#]+)", line)
                if not match or any(skip in line for skip in NOT_MIRRORED):
                    continue
                command = match.group(1).strip().replace('"$t"', "{target}")
                found += 1
                if re.fullmatch(r"python3 scripts/test_\w+\.py", command):
                    continue
                self.assertIn(command, modules, f"{workflow.name}: no module runs this command")
        self.assertGreater(found, 10)


class Selection(unittest.TestCase):
    """The rule of `--changed` (OPTS-232) on an in-memory workspace: a crate, its dependents, widening."""

    def setUp(self):
        self.graph = selection.Graph(
            dirs={"crates/a": "opts-a", "crates/b": "opts-b", "crates/c": "opts-c", "src": "opts"},
            deps={"opts-a": set(), "opts-b": {"opts-a"}, "opts-c": {"opts-b"}, "opts": {"opts-c"}})

    def plan(self, *files, cfg=()):
        return selection.plan(list(files), self.graph, set(cfg))

    def test_a_crate_selects_itself_and_its_dependents(self):
        self.assertEqual(self.plan("crates/a/src/lib.rs").packages, ["opts", "opts-a", "opts-b", "opts-c"])

    def test_a_leaf_crate_selects_only_its_dependents(self):
        self.assertEqual(self.plan("crates/c/src/x.rs").packages, ["opts", "opts-c"])

    def test_the_root_package_is_src(self):
        self.assertEqual(self.plan("src/main.rs").packages, ["opts"])

    def test_a_manifest_or_lockfile_or_build_script_widens_to_the_workspace(self):
        for path in ("crates/b/Cargo.toml", "Cargo.toml", "Cargo.lock", "crates/a/build.rs", ".cargo/config.toml"):
            self.assertIsNone(self.plan(path).packages, path)

    def test_a_shared_crate_widens_to_the_workspace(self):
        limit = selection.SHARED_DEPENDENTS
        try:
            selection.SHARED_DEPENDENTS = 3  # opts-a has three dependents in this graph
            self.assertIsNone(self.plan("crates/a/src/lib.rs").packages)
            self.assertEqual(self.plan("crates/c/src/x.rs").packages, ["opts", "opts-c"])
        finally:
            selection.SHARED_DEPENDENTS = limit

    def test_an_unknown_path_widens_to_the_workspace(self):
        self.assertIsNone(self.plan("mystery/thing.rs").packages)

    def test_docs_select_the_doc_checks_and_no_cargo_module(self):
        found = self.plan("docs/planning/BOARD.md")
        self.assertIn("20-docs", found.modules)
        self.assertEqual(found.packages, [])
        self.assertFalse(set(selection.CARGO_MODULES) & found.modules)

    def test_planning_files_and_their_script_select_the_planning_check(self):
        for path in ("docs/planning/issues/tasks/OPTS-001-x.md", "docs/planning/ISSUES.md", "scripts/planning/planning.py"):
            self.assertIn("20-docs", self.plan(path).modules, path)
        self.assertIn("30-script-tests", self.plan("scripts/planning/planning.py").modules)
        self.assertNotIn("20-docs", self.plan("scripts/local_ci.py").modules)
        self.assertIn("planning.py check", (CHECKS / "20-docs.py").read_text(encoding="utf-8"))

    def test_scripts_select_the_script_tests(self):
        self.assertIn("30-script-tests", self.plan("scripts/local_ci.py").modules)
        self.assertIn("35-shell", self.plan("scripts/local-ci.sh").modules)

    def test_security_checks_run_for_every_change(self):
        for files in ((), ("docs/x.md",), ("crates/a/src/lib.rs",)):
            self.assertLessEqual({"45-deny", "80-advisories", "88-secrets"}, self.plan(*files).modules)

    def test_a_cfg_for_another_system_or_a_manifest_adds_the_other_systems(self):
        found = self.plan("crates/a/src/lib.rs", cfg=("crates/a/src/lib.rs",))
        self.assertTrue(found.os_all)
        self.assertIn("65-other-os", found.modules)
        self.assertFalse(self.plan("crates/a/src/lib.rs").os_all)

    def test_a_cfg_naming_an_operating_system_is_found_inside_any_all_and_not(self):
        for line in ('#[cfg(windows)]', '#[cfg(any(unix, test))]', '#[cfg(all(target_os = "macos", x))]',
                     '#[cfg(not(target_family = "wasm"))]', 'if cfg!(target_os = "linux") {'):
            self.assertIsNotNone(selection.CFG_OS.search(line), line)
        for line in ('#[cfg(test)]', '#[cfg(feature = "audio")]', 'let x = windows_count;'):
            self.assertIsNone(selection.CFG_OS.search(line), line)

    def test_the_merge_tier_runs_the_tests_and_the_commit_tier_does_not(self):
        self.assertEqual(changed.environment("opts-a,opts-b", False)["CI_TEST_NO_RUN"], "0")
        self.assertEqual(changed.environment("opts-a,opts-b", True)["CI_TEST_NO_RUN"], "1")
        self.assertEqual(changed.environment("", False)["CI_PACKAGES"], "*")

    def test_the_commit_tier_is_modules_10_to_50_and_70_plus_the_always_checks(self):
        tier = {name: changed.is_commit_module(name) for name in
                ("10-hygiene", "50-clippy", "55-check", "60-test", "65-other-os", "70-rustdoc", "75-mdbook",
                 "80-advisories", "88-secrets", "90-hardware-targets")}
        self.assertEqual({k for k, v in tier.items() if v},
                         {"10-hygiene", "50-clippy", "60-test", "70-rustdoc", "80-advisories", "88-secrets"})

    def test_the_real_workspace_graph_is_read(self):
        graph = selection.load_graph(ROOT)
        self.assertIn("opts-benchmark", graph.dirs.values())
        self.assertGreater(len(selection.dependents(graph, "opts-types")), 0)
        self.assertIsNone(selection.plan(["Cargo.lock"], graph, set()).packages)


class Evidence(unittest.TestCase):
    """Hook evidence is reused only for the same tree (OPTS-234)."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.log = evidence.evidence_file(self.root)
        self.log.parent.mkdir(parents=True)

    def write(self, *lines):
        self.log.write_text("".join(lines), encoding="utf-8")

    def test_a_pass_for_the_same_tree_is_reused_and_nothing_else(self):
        tree_a, tree_b = "a" * 40, "b" * 40
        self.write(f"2026-12-27T10:00:00Z tree={tree_a} head=1 tests=0 result=pass\n",
                   f"2026-12-27T11:00:00Z tree={tree_b} head=2 tests=0 result=fail\n")
        self.assertIn(f"tree={tree_a}", evidence.covering_line(self.root, tree_a))
        self.assertEqual(evidence.covering_line(self.root, tree_b), "")
        self.assertEqual(evidence.covering_line(self.root, "c" * 40), "")
        self.assertEqual(evidence.covering_line(self.root, ""), "")

    def test_no_evidence_file_means_no_reuse(self):
        self.log.unlink(missing_ok=True)
        self.assertEqual(evidence.covering_line(self.root, "a" * 40), "")

    def test_a_changed_file_gives_a_new_tree_and_the_old_evidence_no_longer_counts(self):
        repo = self.root / "repo"
        repo.mkdir()
        git = lambda *args: subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True,  # noqa: E731
                                           text=True).stdout.strip()
        git("init", "-q")
        git("config", "user.email", "ci@example.invalid")
        git("config", "user.name", "ci")
        (repo / "f.rs").write_text("fn a() {}\n", encoding="utf-8")
        git("add", "f.rs")
        git("commit", "-q", "-m", "one")
        old_tree = git("rev-parse", "HEAD^{tree}")
        self.log = evidence.evidence_file(repo)
        self.log.parent.mkdir(parents=True)
        self.write(f"2026-12-27T10:00:00Z tree={old_tree} head=x tests=0 result=pass\n")
        self.assertNotEqual(evidence.covering_line(repo, old_tree), "")
        (repo / "f.rs").write_text("fn b() {}\n", encoding="utf-8")
        git("commit", "-q", "-am", "two")
        self.assertEqual(evidence.covering_line(repo, git("rev-parse", "HEAD^{tree}")), "")

    def test_only_format_clippy_and_rustdoc_are_reusable(self):
        self.assertEqual(set(evidence.REUSABLE), {"15-format", "50-clippy", "70-rustdoc"})


class Strands(Fixture):
    """Non-building modules run beside the build chain (OPTS-231): the build module sees the quick one run."""

    def test_a_quick_module_runs_while_a_build_module_waits_for_it(self):
        marker = Path(self.logs.parent) / "quick-ran"
        self.add("20-build", f'import time\nstart = time.time()\nwhile not os.path.exists({str(marker)!r}) '
                 f'and time.time() - start < 10:\n    time.sleep(0.05)\n'
                 f'print("overlap", os.path.exists({str(marker)!r}))', "build")
        self.add("30-quick", f'pathlib_marker = open({str(marker)!r}, "w")\npathlib_marker.close()\nprint("quick done")')
        began = time.monotonic()
        code, out = self.run_ci()
        self.assertEqual(code, 0, out)
        self.assertIn("overlap True", out)
        self.assertLess(time.monotonic() - began, 60)

    def test_serial_runs_the_same_modules_in_order(self):
        marker = Path(self.logs.parent) / "quick-ran-serial"
        self.add("20-build", f'print("overlap", os.path.exists({str(marker)!r}))', "build")
        self.add("30-quick", f'open({str(marker)!r}, "w").close()\nprint("quick done")')
        code, out = self.run_ci("--serial")
        self.assertEqual(code, 0, out)
        self.assertIn("overlap False", out)  # the build module ran first, as listed


class Console(unittest.TestCase):
    """`runner.echo` is called by both strands at once (OPTS-254)."""

    class SlowStream:
        """Gives the other thread its turn between two writes."""

        def __init__(self):
            self.text = ""

        def write(self, part):
            self.text += part
            time.sleep(0.002)

        def flush(self):
            pass

    def test_lines_of_two_strands_do_not_run_into_each_other(self):
        stream, before = self.SlowStream(), sys.stdout
        strands = [threading.Thread(target=lambda n=name: [runner.echo("x", f"{n} | ") for _ in range(20)])
                   for name in ("10-a", "65-o")]
        sys.stdout = stream
        try:
            for strand in strands:
                strand.start()
            for strand in strands:
                strand.join()
        finally:
            sys.stdout = before
        self.assertEqual(sorted(stream.text.splitlines()), ["10-a | x"] * 20 + ["65-o | x"] * 20)


if __name__ == "__main__":
    unittest.main()
