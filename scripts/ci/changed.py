"""The `--changed` mode of local_ci.py (OPTS-232, OPTS-235, OPTS-234).

It compares HEAD with the base (origin/master, else master, or `--base`), plans the modules with
selection.py, and returns the modules of the tier:
- `merge` (default): every planned module, with the cargo modules on the selected packages.
- `commit`: the modules 10 to 50 without 55, and 70, plus 80 and 88 (always), plus 60 compiling the test
  binaries of the selected packages without running them (CI_TEST_NO_RUN=1). Not a merge check.
OPTS-234: in the merge tier a module in evidence.REUSABLE is reused from hook evidence for the same tree.
"""
from __future__ import annotations

from pathlib import Path

import cilib
import selection

BASES = ("origin/master", "master")


def resolve_base(base: str | None) -> str:
    """The ref to compare with; ValueError when none exists (the gate then does not guess)."""
    for ref in ([base] if base else BASES):
        if cilib.output(["git", "rev-parse", "--verify", "-q", f"{ref}^{{commit}}"]):
            return ref
    raise ValueError("no base to compare with (origin/master, master): fetch it or pass --base")


def diff_files(ref: str) -> list[str]:
    """Paths changed between the base and HEAD (renames shown as delete and add)."""
    listed = cilib.output(["git", "diff", "--name-only", "--no-renames", f"{ref}...HEAD"])
    return [line for line in listed.splitlines() if line]


def cfg_files(files: list[str], root: Path) -> set[str]:
    """Changed Rust files that name an operating system in `cfg` (CLAUDE.md section 4: then --os all)."""
    found = set()
    for name in files:
        path = root / name
        if name.endswith(".rs") and path.is_file():
            if selection.CFG_OS.search(path.read_text(encoding="utf-8", errors="replace")):
                found.add(name)
    return found


def is_commit_module(name: str) -> bool:
    """Whether a module runs in the commit tier (OPTS-235)."""
    number = int(name.split("-", 1)[0])
    return name in selection.ALWAYS or (number <= 50 and number != 55) or number == 70 or name == "60-test"


def select(modules: list, options, root: Path) -> tuple[list, dict[str, str], list[str], bool]:
    """Returns (modules to run, extra environment, lines for the summary header, whether every system is needed)."""
    ref = resolve_base(options.base)
    files = diff_files(ref)
    plan = selection.plan(files, selection.load_graph(root), cfg_files(files, root))
    commit = options.tier == "commit"
    names = {n for n in plan.modules if is_commit_module(n)} if commit else plan.modules
    chosen = [m for m in modules if m.name in names]
    packages = "*" if plan.packages is None else ",".join(plan.packages)
    lines = [f"base:     {ref} ({len(files)} changed path(s)), tier {options.tier}",
             f"packages: {packages or 'none'}"] + [f"reason:   {reason}" for reason in plan.reasons]
    return chosen, environment(packages, commit), lines, plan.os_all


def environment(packages: str, commit: bool) -> dict[str, str]:
    """The environment of the cargo modules: the packages, and no test run in the commit tier (OPTS-235).
    The merge tier runs every test of the selected packages (decision 0091)."""
    return {"CI_PACKAGES": packages or "*", "CI_TEST_NO_RUN": "1" if commit else "0"}
