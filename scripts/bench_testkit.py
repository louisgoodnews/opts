#!/usr/bin/env python3
"""Shared helpers for the bench kit tests (OPTS-208): spec, scratch folder, in-memory .glb builders.

Not a test module (no test_ prefix). Synthetic .glb containers are built in memory; no .glb file
is committed (AT8). Imported by scripts/test_bench_export.py and scripts/test_bench_glb.py.
"""
import json
import struct
import sys
from pathlib import Path

# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
SCRATCH.mkdir(parents=True, exist_ok=True)

KITS = Path(__file__).resolve().parent.parent / "sdk" / "kits"
if str(KITS) not in sys.path:
    sys.path.insert(0, str(KITS))

import bench_geom  # noqa: E402

SPEC = {"type": "scenery.bench", "length_m": 2.0, "depth_m": 0.5, "seat_height_m": 0.45,
        "slats": 6, "material": "wood_placeholder"}


def outward(quad, corners, centre):
    """True when the quad's normal (from its first three corners) points away from the centre."""
    a, b, c = (corners[i] for i in quad[:3])
    ab = [b[i] - a[i] for i in range(3)]
    ac = [c[i] - a[i] for i in range(3)]
    normal = [ab[1] * ac[2] - ab[2] * ac[1], ab[2] * ac[0] - ab[0] * ac[2], ab[0] * ac[1] - ab[1] * ac[0]]
    away = [a[i] - centre[i] for i in range(3)]
    return sum(normal[i] * away[i] for i in range(3)) > 0


def glb_bytes(doc, body_override=None):
    """Return the bytes of a .glb whose JSON chunk is `doc` (or the raw `body_override` bytes)."""
    body = body_override if body_override is not None else json.dumps(doc).encode("utf-8")
    body += b" " * (-len(body) % 4)
    total = 12 + 8 + len(body)
    return struct.pack("<4sII", b"glTF", 2, total) + struct.pack("<II", len(body), 0x4E4F534A) + body


def document(spec):
    """A synthetic document with the expected counts and bounds of the spec (one primitive)."""
    expected = bench_geom.expected(spec)
    accessors = [
        {"count": expected["vertices"], "min": expected["min"], "max": expected["max"]},
        {"count": expected["triangles"] * 3},
    ]
    primitive = {"attributes": {"POSITION": 0}, "indices": 1, "material": 0}
    return {"asset": {"version": "2.0"}, "accessors": accessors, "meshes": [{"primitives": [primitive]}]}
