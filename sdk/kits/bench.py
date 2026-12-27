#!/usr/bin/env python3
"""Bench kit: spec check for one static scenery bench (ISS-208, step 1).

The spec is `spec.json`, in metres, Y-up (strategy 206, section 4.2). This module checks the
spec with the standard library only, so it runs without Blender. The glTF export (step 2) is
not part of this file yet. Run as a plain script:

    python3 sdk/kits/bench.py --spec <job>/spec.json

Exit codes: 0 spec is valid, 1 spec is invalid (every problem is printed), 2 file unreadable.
"""
import json
import math
import re
import sys
from pathlib import Path

SPEC_TYPE = "scenery.bench"
# Bounds are placeholders chosen for this step: the owner has not set them (strategy 206, 4.2).
LIMITS = {
    "length_m": (0.5, 10.0),
    "depth_m": (0.1, 3.0),
    "seat_height_m": (0.1, 1.2),
    "slats": (1, 50),
}
REQUIRED_KEYS = frozenset({"type", "length_m", "depth_m", "seat_height_m", "slats", "material"})
MATERIAL_PATTERN = re.compile(r"[a-z][a-z0-9_]{0,63}")


def _is_number(value):
    """True for an int or float, but not for a bool."""
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def _shown(value):
    """The value as printed in a problem; a huge integer is named, not spelled out."""
    if isinstance(value, int) and value.bit_length() > 64:
        return "(a very large integer)"
    return str(value)


def _check_length(name, value, low, high):
    """Return the problems with one metre value."""
    # Only floats go to isfinite: it raises OverflowError for an int beyond the float range.
    if not _is_number(value) or (isinstance(value, float) and not math.isfinite(value)):
        return [f"{name} must be a finite number"]
    if not low <= value <= high:
        return [f"{name} = {_shown(value)} is outside {low}..{high}"]
    return []


def _check_slats(value):
    """Return the problems with the slat count."""
    low, high = LIMITS["slats"]
    if isinstance(value, bool) or not isinstance(value, int):
        return ["slats must be an integer"]
    if not low <= value <= high:
        return [f"slats = {_shown(value)} is outside {low}..{high}"]
    return []


def check_spec(spec):
    """Return a list of problems with the parsed spec; an empty list means it is valid."""
    if not isinstance(spec, dict):
        return ["spec must be a JSON object"]
    problems = []
    missing = sorted(REQUIRED_KEYS - spec.keys())
    unknown = sorted(spec.keys() - REQUIRED_KEYS)
    if missing:
        problems.append(f"missing keys: {', '.join(missing)}")
    if unknown:
        problems.append(f"unknown keys: {', '.join(unknown)}")
    if spec.get("type") != SPEC_TYPE:
        problems.append(f"type must be \"{SPEC_TYPE}\"")
    for name in ("length_m", "depth_m", "seat_height_m"):
        if name in spec:
            problems += _check_length(name, spec[name], *LIMITS[name])
    if "slats" in spec:
        problems += _check_slats(spec["slats"])
    material = spec.get("material")
    if "material" in spec and not (isinstance(material, str) and MATERIAL_PATTERN.fullmatch(material)):
        problems.append("material must be a lower-case identifier (a-z, 0-9, _)")
    return problems


def load_spec(path):
    """Read and parse the spec file; raises OSError or ValueError when it cannot be used."""
    return json.loads(Path(path).read_text(encoding="utf-8"))


def main(argv):
    """Check the spec named by --spec; return the process exit code."""
    if "--spec" not in argv or argv.index("--spec") + 1 >= len(argv):
        print("usage: bench.py --spec <spec.json>", file=sys.stderr)
        return 2
    path = argv[argv.index("--spec") + 1]
    try:
        spec = load_spec(path)
    except (OSError, ValueError) as error:
        print(f"cannot read spec: {error}", file=sys.stderr)
        return 2
    problems = check_spec(spec)
    for problem in problems:
        print(f"spec error: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
