#!/usr/bin/env python3
"""Move inline unit-test modules to `<module>/tests/unit.rs` (OPTS-337, decision 0094).

A file `src/<stem>.rs` with an inline `#[cfg(test)] mod tests { ... }` block keeps the test
module, but its body moves to `src/<stem>/tests/unit.rs`, and the file declares it with
`#[cfg(test)] #[path = "<stem>/tests/unit.rs"] mod tests;`. For a module root (`lib.rs`, `main.rs`,
`mod.rs`) the body goes to `<dir>/tests/unit.rs`. The test module stays a child of the module it
tests, so private items stay reachable; only the file moves.

Usage:
    python3 scripts/migration/move_inline_tests.py            dry run: list what would move
    python3 scripts/migration/move_inline_tests.py --apply    move, then run rustfmt on the new files
    python3 scripts/migration/move_inline_tests.py --check    exit 1 while any inline test module is left

Files the script does not handle are listed and left alone: a block that does not end at a column-0
closing brace, a file with two test modules, or a `tests` path that already exists.
Standard library only. Run it from the repository root.
"""

from __future__ import annotations

import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
START = re.compile(r"^#\[cfg\(test\)\]\s*$")
MOD = re.compile(r"^mod tests \{\s*$")
MODULE_ROOTS = {"lib.rs", "main.rs", "mod.rs"}


def find_block(lines: list) -> tuple | None:
    """(start, end) line indexes of `#[cfg(test)] mod tests { ... }` at column 0, or None."""
    starts = [i for i in range(len(lines) - 1) if START.match(lines[i]) and MOD.match(lines[i + 1])]
    if len(starts) != 1:
        return None
    start = starts[0]
    end = next((i for i in range(start + 2, len(lines)) if lines[i] == "}"), None)
    if end is None:
        return None
    return start, end


def target_for(path: pathlib.Path) -> tuple[str, pathlib.Path]:
    """The `#[path]` string (relative to the file's own folder) and the file the body goes to."""
    if path.name in MODULE_ROOTS:
        folder = path.parent
        return "tests/unit.rs", folder / "tests" / "unit.rs"
    folder = path.parent / path.stem
    return f"{path.stem}/tests/unit.rs", folder / "tests" / "unit.rs"


def plan(path: pathlib.Path) -> str | None:
    """None when the file can move; otherwise the reason it is left alone."""
    lines = path.read_text(encoding="utf-8").split("\n")
    if find_block(lines) is None:
        return "no single inline test module at column 0 that ends with a column-0 brace"
    _, dest = target_for(path)
    if dest.exists():
        return f"{dest.relative_to(ROOT)} already exists"
    return None


INCLUDE = re.compile(r'(include_str!|include_bytes!|include!)\("([^"]+)"\)')


def rebase_includes(line: str, old_dir: pathlib.Path, new_dir: pathlib.Path) -> str:
    """A relative `include_str!` path is relative to the file that holds it; the body moves one level down."""
    def fix(m):
        if pathlib.Path(m.group(2)).is_absolute():
            return m.group(0)
        target = (old_dir / m.group(2)).resolve()
        rel = os.path.relpath(target, new_dir.resolve()).replace(os.sep, "/")
        return f'{m.group(1)}("{rel}")'
    return INCLUDE.sub(fix, line)


def move(path: pathlib.Path) -> pathlib.Path:
    lines = path.read_text(encoding="utf-8").split("\n")
    start, end = find_block(lines)
    rel, dest = target_for(path)
    body = [line[4:] if line.startswith("    ") else line for line in lines[start + 2:end]]
    body = [rebase_includes(line, path.parent, dest.parent) for line in body]
    dest.parent.mkdir(parents=True, exist_ok=True)
    header = f"//! Unit tests of `{path.relative_to(ROOT / 'crates').as_posix() if 'crates' in path.parts else path.name}`.\n\n"
    dest.write_text(header + "\n".join(body).strip("\n") + "\n", encoding="utf-8")
    replacement = ["#[cfg(test)]", f'#[path = "{rel}"]', "mod tests;"]
    path.write_text("\n".join(lines[:start] + replacement + lines[end + 1:]), encoding="utf-8")
    return dest


def candidates() -> list:
    """Every crate file that has an inline test module; files that already name a sibling file are not."""
    out = []
    for p in sorted((ROOT / "crates").rglob("*.rs")):
        if "tests" in p.parts or "target" in p.parts:
            continue
        lines = p.read_text(encoding="utf-8").split("\n")
        if find_block(lines) is not None:
            out.append(p)
    return out


def main(argv: list) -> int:
    files = candidates()
    if "--check" in argv:
        left = [p for p in files if find_block(p.read_text(encoding="utf-8").split("\n"))]
        for p in left:
            print(f"inline test module left: {p.relative_to(ROOT)}")
        return 1 if left else 0
    movable, skipped = [], []
    for path in files:
        reason = plan(path)
        (skipped if reason else movable).append((path, reason))
    print(f"{len(movable)} files can move, {len(skipped)} are left alone")
    for path, reason in skipped:
        print(f"  skip {path.relative_to(ROOT)}: {reason}")
    if "--apply" not in argv:
        return 0
    made = [move(path) for path, _ in movable]
    if made:
        subprocess.run(["rustfmt", "--edition", "2021", *map(str, made)], check=True)
    print(f"moved {len(made)} test modules")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
