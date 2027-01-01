#!/usr/bin/env python3
"""Size guard for the SDK primer (OPTS-212, strategy 206 section 6, research 204 section Context budget).

Two limits, both in KiB (1 KiB = 1024 bytes):

* the always-loaded payload, `sdk/primer.md` plus `sdk/index.json`, is at most 16 KiB;
* each topic file under `sdk/topics/` is at most 60 KiB.

The index must agree with the folder: every topic it names exists, and every file in
`sdk/topics/` is named by it. Standard library only.

    python3 scripts/sdk_size_check.py            check the repository's `sdk/` folder
    python3 scripts/sdk_size_check.py --sdk DIR  check another folder (used by the tests)

Exit codes: 0 pass, 1 a rule failed. Every problem is printed with its rule name.
"""
import argparse
import json
import sys
from pathlib import Path

ALWAYS_LOADED_LIMIT = 16 * 1024
TOPIC_LIMIT = 60 * 1024
ROOT = Path(__file__).resolve().parent.parent
PRIMER = "primer.md"
INDEX = "index.json"


def _size(path: Path) -> int:
    return path.stat().st_size if path.is_file() else 0


def _load_index(sdk: Path, problems: list[str]) -> dict:
    """Parse the index; a missing or broken file is one problem, not a crash."""
    try:
        data = json.loads((sdk / INDEX).read_text(encoding="utf-8"))
    except (OSError, ValueError) as err:
        problems.append(f"index: {INDEX} cannot be read as JSON ({err.__class__.__name__})")
        return {"topics": []}
    return data if isinstance(data, dict) else {"topics": []}


def _check_index(sdk: Path, index: dict, problems: list[str]) -> None:
    """Rule IDX: every indexed file exists, ids are unique, and no topic is left unlisted."""
    listed: set[str] = set()
    ids: set[str] = set()
    for entry in index.get("topics", []):
        file = str(entry.get("file", ""))
        if entry.get("id") in ids:
            problems.append(f"IDX: duplicate topic id {entry.get('id')!r}")
        ids.add(str(entry.get("id")))
        if not (sdk / file).is_file():
            problems.append(f"IDX: indexed file {file!r} does not exist")
        listed.add(file)
    for path in sorted((sdk / "topics").glob("*.md")):
        if f"topics/{path.name}" not in listed:
            problems.append(f"IDX: topics/{path.name} is not named in {INDEX}")


def check(sdk: Path) -> tuple[list[str], dict]:
    """Return (problems, measured sizes in bytes) for one SDK folder."""
    problems: list[str] = []
    index = _load_index(sdk, problems)
    always = sorted({PRIMER, INDEX, *map(str, index.get("always_loaded", []))})
    payload = sum(_size(sdk / name) for name in always)
    if payload > ALWAYS_LOADED_LIMIT:
        problems.append(f"SIZE-A: always-loaded payload {payload} B exceeds {ALWAYS_LOADED_LIMIT} B")
    sizes = {"always_loaded": payload, "topics": {}}
    for path in sorted((sdk / "topics").glob("*.md")):
        size = _size(path)
        sizes["topics"][path.name] = size
        if size > TOPIC_LIMIT:
            problems.append(f"SIZE-T: topics/{path.name} is {size} B, over {TOPIC_LIMIT} B")
    _check_index(sdk, index, problems)
    return problems, sizes


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--sdk", type=Path, default=ROOT / "sdk", help="the SDK folder")
    args = parser.parse_args(argv)
    problems, sizes = check(args.sdk)
    print(f"always-loaded payload: {sizes['always_loaded']} B of {ALWAYS_LOADED_LIMIT} B")
    for name, size in sizes["topics"].items():
        print(f"topic {name}: {size} B of {TOPIC_LIMIT} B")
    for problem in problems:
        print(f"FAIL {problem}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
