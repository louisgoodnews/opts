#!/usr/bin/env python3
"""Tests of `local-ci.sh`: exit codes, skips, selection and logs, with small fake modules; and that
the real modules are complete and cover the commands of the GitHub workflows.
Run: python3 scripts/test_local_ci.py"""
import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHECKS = ROOT / "scripts" / "ci" / "checks"
MODULE = """# desc: fake
# group: {group}
# mirrors: local only
source "{root}/scripts/ci/lib.sh"
{body}
ci_done
"""
# Workflow commands that prepare the CI machine or need another platform; the README names the gaps.
NOT_MIRRORED = ("apt-get", "rustup", "set -o", "cargo test --workspace --no-fail-fast", "cargo test -p",
                "cargo check -p")


class Runner(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.checks, self.logs = Path(tmp.name) / "checks", Path(tmp.name) / "logs"
        self.checks.mkdir()

    def add(self, name, body, group="fast"):
        (self.checks / f"{name}.sh").write_text(
            MODULE.format(group=group, root=ROOT, body=body), encoding="utf-8")

    def run_ci(self, *args):
        env = {**os.environ, "CI_CHECKS_DIR": str(self.checks), "CI_LOG_ROOT": str(self.logs)}
        done = subprocess.run(["bash", str(ROOT / "scripts" / "local-ci.sh"), *args],
                              capture_output=True, text=True, env=env, check=False)
        return done.returncode, done.stdout + done.stderr

    def test_all_pass(self):
        self.add("10-a", 'ci_step "one" true')
        code, out = self.run_ci()
        self.assertEqual(code, 0, out)
        self.assertIn("Local CI PASSED", out)

    def test_a_failure_fails_the_run_and_the_rest_still_runs(self):
        self.add("10-a", 'ci_step "bad" false\nci_step "after" echo step-two-ran')
        self.add("20-b", 'ci_step "good" echo module-two-ran')
        code, out = self.run_ci()
        self.assertEqual(code, 1, out)
        self.assertIn("FAIL bad (exit 1", out)
        self.assertIn("step-two-ran", out)
        self.assertIn("module-two-ran", out)

    def test_a_module_that_crashes_is_a_failure(self):
        self.add("10-a", "exit 3")
        self.assertEqual(self.run_ci()[0], 1)

    def test_fail_fast_names_what_did_not_run(self):
        self.add("10-a", 'ci_step "bad" false')
        self.add("20-b", 'ci_step "good" true')
        code, out = self.run_ci("--fail-fast")
        self.assertEqual(code, 1)
        self.assertIn("not run: 20-b", out)

    def test_missing_tool_is_reported_as_skipped_and_fails_only_with_strict(self):
        self.add("10-a", 'ci_need no-such-tool-opts "install it"')
        code, out = self.run_ci()
        self.assertEqual(code, 0, out)
        self.assertIn("1 module(s) skipped", out)
        self.assertEqual(self.run_ci("--strict")[0], 1)

    def test_groups_only_and_skip(self):
        for name, group in (("10-a", "fast"), ("20-b", "build"), ("30-c", "extra")):
            self.add(name, f'ci_step "s" echo ran-{name}', group)
        for args, want in (((), "ab"), (("--fast",), "a"), (("--all",), "abc"),
                           (("--only", "c"), "c"), (("--skip", "20-b"), "a")):
            _, out = self.run_ci(*args)
            ran = "".join(re.findall(r"^ran-\d+-(\w)", out, re.MULTILINE))
            self.assertEqual(ran, want, args)

    def test_unknown_name_or_empty_selection_is_an_error_not_a_pass(self):
        self.add("10-a", 'ci_step "one" true')
        for args in (("--only", "clipy"), ("--skip", "nope"), ("--skip", "a"), ("--only",), ("--what",)):
            self.assertEqual(self.run_ci(*args)[0], 2, args)

    def test_logs_hold_the_command_and_the_summary(self):
        self.add("10-a", 'ci_step "one" echo hello')
        self.run_ci()
        run = Path((self.logs / "latest").read_text(encoding="utf-8").strip())
        self.assertIn("run: echo hello", (run / "10-a.log").read_text(encoding="utf-8"))
        self.assertIn("Local CI PASSED", (run / "summary.txt").read_text(encoding="utf-8"))


class RealModules(unittest.TestCase):
    def test_every_module_has_its_header_and_a_readme_row(self):
        readme = (CHECKS.parent / "README.md").read_text(encoding="utf-8")
        for path in CHECKS.glob("*.sh"):
            text = path.read_text(encoding="utf-8")
            self.assertRegex(text, r"(?m)^# desc: \S", path.name)
            self.assertRegex(text, r"(?m)^# mirrors: \S", path.name)
            self.assertTrue(text.rstrip().endswith("ci_done"), path.name)
            group = re.search(r"(?m)^# group: (fast|build|extra)$", text)
            self.assertIsNotNone(group, path.name)
            self.assertIn(f"| `{path.stem}` | {group.group(1)} |", readme)

    def test_every_workflow_command_has_a_module(self):
        modules = "\n".join(p.read_text(encoding="utf-8") for p in CHECKS.glob("*.sh"))
        modules = re.sub(r"scripts/test_\*\.py", "ALL-SCRIPT-TESTS", modules)
        self.assertIn("ALL-SCRIPT-TESTS", modules)
        found = 0
        for workflow in (ROOT / ".github" / "workflows").glob("*.yml"):
            for line in workflow.read_text(encoding="utf-8").splitlines():
                match = re.search(r"(?:^|run: |\s)((?:cargo|python3|mdbook) [^|#]+)", line)
                if not match or any(skip in line for skip in NOT_MIRRORED):
                    continue
                command = match.group(1).strip().replace("$t", "$target")
                found += 1
                if re.fullmatch(r"python3 scripts/test_\w+\.py", command):
                    continue
                self.assertIn(command, modules, f"{workflow.name}: no module runs this command")
        self.assertGreater(found, 10)


if __name__ == "__main__":
    unittest.main()
