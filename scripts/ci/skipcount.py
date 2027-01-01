"""Counts the tests that a module skipped inside its own run (OPTS-244).

A module such as `30-script-tests` runs unittest files, and unittest prints `OK (skipped=6)` or
`FAILED (failures=1, skipped=6)` for each file. cilib writes a `STEP  <file>` line before each file,
so the count can name the file. The runner reads these marks from the module's log after the module
ends; they change no result and no exit code, they only reach the summary.
"""
import re

_STEP = re.compile(r"\] STEP  (\S.*?)\s*$")
_MARK = re.compile(r"^(?:OK|FAILED) \(.*\bskipped=(\d+)")


def inner_skips(text: str, module: str) -> list[tuple[str, int]]:
    """(name, count) for each unittest run in `text` that skipped tests. The name is the last `STEP`
    before the run without its `.py` suffix, or the module's name when no step came before it."""
    found: dict[str, int] = {}
    name = module
    for line in text.splitlines():
        step = _STEP.search(line)
        if step:
            name = step.group(1).removesuffix(".py")
            continue
        mark = _MARK.match(line)
        if mark and int(mark.group(1)) > 0:
            found[name] = found.get(name, 0) + int(mark.group(1))
    return list(found.items())


def summary_line(module: str, found: list[tuple[str, int]]) -> str:
    """The summary line of one module that skipped tests, for example
    `30-script-tests: 8 test(s) skipped inside the module (test_blender_detect 6, test_linux_only 2)`.
    It starts with the module name, never with PASS, FAIL or SKIP, so `gate.py` does not read it as a result."""
    total = sum(count for _, count in found)
    parts = ", ".join(f"{name} {count}" for name, count in found)
    return f"{module}: {total} test(s) skipped inside the module ({parts})"
