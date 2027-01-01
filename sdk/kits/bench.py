#!/usr/bin/env python3
"""Bench kit: spec check and glTF export for one static scenery bench (OPTS-208, steps 1 and 2).

The spec is `spec.json`, in metres, Y-up (strategy 206, section 4.2). The spec check and the
verification use the standard library only; the export runs in Blender's Python (bench_bpy.py):

    python3 sdk/kits/bench.py --spec <job>/spec.json
    blender -b --factory-startup --python sdk/kits/bench.py -- --spec <job>/spec.json --out <job>/out/bench.glb

Exit codes: 0 ok (with --out, the export's SHA-256 is printed), 1 spec invalid (all problems
printed), 2 unreadable file or usage, 3 export needs Blender (no bpy), 4 export fails V2 or V3.
"""
import json
import math
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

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


def _args(argv):
    """Return the arguments after Blender's `--` separator, or argv itself when there is none."""
    return argv[argv.index("--") + 1:] if "--" in argv else argv


def _value(args, flag):
    """Return the value after `flag`, or None when the flag is absent or has no value."""
    if flag not in args or args.index(flag) + 1 >= len(args):
        return None
    return args[args.index(flag) + 1]


def run_export(spec, out):
    """Export the bench to `out` through Blender, verify it and print its SHA-256; return the exit code."""
    try:
        import bench_bpy
    except ImportError:
        print("export needs Blender's Python (bpy): run bench.py with blender -b --python", file=sys.stderr)
        return 3
    import bench_geom
    import bench_glb
    import bench_verify
    bench_bpy.export_glb(spec, out)
    try:
        doc = bench_glb.read_glb(out)
    except (OSError, bench_glb.GlbError) as error:
        print(f"export error: {error}", file=sys.stderr)
        return 4
    problems = bench_verify.verify_document(doc, bench_geom.expected(spec))
    for problem in problems:
        print(f"export error: {problem}", file=sys.stderr)
    if problems:
        return 4
    print(bench_verify.sha256_file(out))
    return 0


def main(argv):
    """Check the spec named by --spec, then export it when --out is given; return the exit code."""
    args = _args(argv)
    path = _value(args, "--spec")
    if path is None:
        print("usage: bench.py --spec <spec.json> [--out <bench.glb>]", file=sys.stderr)
        return 2
    try:
        spec = load_spec(path)
    except (OSError, ValueError) as error:
        print(f"cannot read spec: {error}", file=sys.stderr)
        return 2
    problems = check_spec(spec)
    for problem in problems:
        print(f"spec error: {problem}", file=sys.stderr)
    if problems:
        return 1
    if "--out" not in args:
        return 0
    out = _value(args, "--out")
    if out is None:
        print("usage: --out needs a path", file=sys.stderr)
        return 2
    return run_export(spec, out)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
