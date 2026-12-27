#!/usr/bin/env python3
"""Tests of `local_ci.py`: exit codes, skips, selection and logs, with small fake modules; the check
for other operating systems; and that the real modules cover the commands of the GitHub workflows.
Run: python3 scripts/test_local_ci.py"""
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)
CHECKS = ROOT / "scripts" / "ci" / "checks"
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import crosstools  # noqa: E402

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
            ran = "".join(re.findall(r"^ran-\d+-(\w)", out, re.MULTILINE))
            self.assertEqual(ran, want, args)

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
    """The runner takes the build lock for the modules that build, whoever started it (ISS-229)."""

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
    `--os` fails the module, without `--os` the module still skips (ISS-198)."""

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


if __name__ == "__main__":
    unittest.main()
