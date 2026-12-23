#!/usr/bin/env python3
"""Idle-machine gate for performance runs (M-0183, audit §7.3). Reads the machine state and refuses
a run that would not be evidence; it takes and holds no lock.

Prints one JSON line (timestamp, `uptime`, load averages, thread count, state of `game.lock` and
`heavy.lock`, verdict) so that a report can paste it. Exit code 0 when the 1-minute load average is
below the limit (default 2.0, for 16 threads), 3 when it is not (the run is invalid, CLAUDE.md §5), 2 when the system
has no load average (Windows), so nothing can be said about the run.

The gate reads one moment only. The protocol asks for 60 s below the limit before a run; the
operator waits for that, then runs this script right before the run and pastes its line.

Lock files: `game.lock` in $OPTS_SCRATCH and `heavy.lock` in $RUSTRIM_SCRATCH; each defaults to the
scratch folder under the home directory's nvme2n1 tree. A missing file is reported as `absent`.

  python3 scripts/measure_gate.py [--max-load 2.0]

Protocol: docs/src/architecture/performance-measurement-protocol.md
"""
import argparse
import json
import os
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXIT_OK = 0
EXIT_BUSY = 3
EXIT_UNKNOWN = 2
DEFAULT_MAX_LOAD = 2.0


SCRATCH_DEFAULT = Path(os.path.expanduser("~/nvme2n1/Dokumente/opts-scratch"))


def lock_dir(env: str, default: Path = SCRATCH_DEFAULT) -> Path:
    """Directory of a lock file: the environment variable, else the default scratch folder."""
    value = os.environ.get(env)
    return Path(value) if value else default


def lock_state(path: Path) -> dict:
    """`absent`, or `present` with size and modification time; `unknown` when the folder itself is
    missing (the variable points nowhere), so a missing folder is never read as a free machine.
    Never opens the lock for writing."""
    if not path.parent.is_dir():
        return {"path": str(path), "state": "unknown", "reason": "folder not found; set the variable"}
    if not path.exists():
        return {"path": str(path), "state": "absent"}
    stat = path.stat()
    mtime = datetime.fromtimestamp(stat.st_mtime, timezone.utc).isoformat(timespec="seconds")
    return {"path": str(path), "state": "present", "bytes": stat.st_size, "mtime": mtime}


def uptime_line() -> str | None:
    """Output of the `uptime` command, or None when it is not available."""
    try:
        out = subprocess.run(["uptime"], capture_output=True, text=True, check=True, timeout=5)
    except (OSError, subprocess.SubprocessError):
        return None
    return out.stdout.strip()


def build_record(now: datetime, loads: tuple[float, float, float], threads: int, locks: dict,
                 uptime: str | None, max_load: float) -> dict:
    """The JSON record; `valid` is false when the 1-minute load is at or above the limit."""
    load1 = loads[0]
    valid = load1 < max_load
    return {
        "timestamp": now.isoformat(timespec="seconds"),
        "uptime": uptime,
        "load": {"1m": loads[0], "5m": loads[1], "15m": loads[2]},
        "threads": threads,
        "max_load_1m": max_load,
        "locks": locks,
        "valid": valid,
        "verdict": "ok" if valid else f"invalid: 1-minute load {load1:.2f} is at or above {max_load:g}",
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--max-load", type=float, default=DEFAULT_MAX_LOAD,
                        help="refuse when the 1-minute load average is at or above this (default 2.0)")
    args = parser.parse_args(argv)
    if not hasattr(os, "getloadavg"):
        print("measure_gate: this system has no load average; the run cannot be judged", file=sys.stderr)
        return EXIT_UNKNOWN
    loads = os.getloadavg()
    locks = {
        "game.lock": lock_state(lock_dir("OPTS_SCRATCH") / "game.lock"),
        "heavy.lock": lock_state(lock_dir("RUSTRIM_SCRATCH") / "heavy.lock"),
    }
    record = build_record(datetime.now(timezone.utc), loads, os.cpu_count() or 0, locks,
                          uptime_line(), args.max_load)
    print(json.dumps(record, sort_keys=True))
    if not record["valid"]:
        print(f"measure_gate: {record['verdict']}; abort the run and retry after 60 s below the limit",
              file=sys.stderr)
        return EXIT_BUSY
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
