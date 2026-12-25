"""The lifecycle record of each branch, kept in the git common directory.

The common directory is shared by every worktree of the repository and is never committed, so
the record survives removing a worktree and does not appear in `git status`.
"""
from __future__ import annotations

import json
import os
import pathlib
import re
from datetime import datetime, timezone

SCHEMA = 1
_UNSAFE = re.compile(r"[^A-Za-z0-9._-]")


def now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def _dir(common: pathlib.Path) -> pathlib.Path:
    return common / "prflow"


def record_path(common: pathlib.Path, branch: str) -> pathlib.Path:
    """`agent/foo` becomes `agent__foo.json`; slashes are the only character that needs changing."""
    return _dir(common) / (_UNSAFE.sub("__", branch) + ".json")


def new_record(branch: str, base: str, head_sha: str) -> dict:
    return {
        "schema": SCHEMA,
        "branch": branch,
        "base": base,
        "state": "local",
        "number": None,
        "url": None,
        "head_sha": head_sha,
        "gates": [],
        "events": [],
        "rejected_reason": None,
    }


def load(common: pathlib.Path, branch: str) -> dict | None:
    path = record_path(common, branch)
    if not path.exists():
        return None
    record = json.loads(path.read_text(encoding="utf-8"))
    if record.get("schema") != SCHEMA:
        raise ValueError(f"{path}: unknown schema {record.get('schema')!r}")
    return record


def save(common: pathlib.Path, record: dict) -> pathlib.Path:
    """Write atomically: a crash leaves the old record, never a half-written one."""
    path = record_path(common, record["branch"])
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(".json.tmp")
    tmp.write_text(json.dumps(record, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    os.replace(tmp, path)
    return path


def add_event(record: dict, action: str, **detail) -> None:
    record["events"].append({"at": now(), "action": action, "detail": detail})


def latest_gate(record: dict, mode: str, sha: str) -> dict | None:
    """The most recent gate run of `mode` on exactly `sha`."""
    matches = [g for g in record["gates"] if g["mode"] == mode and g["sha"] == sha]
    return matches[-1] if matches else None
