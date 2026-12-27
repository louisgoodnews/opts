#!/usr/bin/env python3
"""Compares a bench export with the expected values (V2 counts, V3 pivot and footprint) and hashes it.

Plain Python, no Blender. Every problem names its rule (V2 or V3), so a failing export says why
(strategy 206, sections 4.5 and 4.6, AT4). The SHA-256 is the AT1 value: two runs must print the same.
"""
import hashlib

import bench_glb
from bench_geom import UNIT_TOLERANCE_M

COUNT_KEYS = ("vertices", "triangles", "material_slots")


def check_counts(found, expected):
    """V2: vertices, triangles and material slots must equal the expected values exactly."""
    return [f"V2 counts: {key} is {found[key]}, expected {expected[key]}"
            for key in COUNT_KEYS if found[key] != expected[key]]


def check_bounds(low, high, expected, tolerance=UNIT_TOLERANCE_M):
    """V3: the lowest y is 0 within `tolerance`, and the x and z spans equal the expected footprint."""
    problems = []
    if abs(low[1] - expected["min"][1]) > tolerance:
        problems.append(f"V3 pivot: lowest y is {low[1]}, expected 0 within {tolerance} m")
    for axis, name in ((0, "x"), (2, "z")):
        span = high[axis] - low[axis]
        wanted = expected["max"][axis] - expected["min"][axis]
        if abs(span - wanted) > tolerance:
            problems.append(f"V3 units: {name} span is {span}, expected {wanted} within {tolerance} m")
    return problems


def verify_document(doc, expected):
    """Return every V2 and V3 problem of a parsed .glb document; an empty list means it matches."""
    low, high = bench_glb.bounds(doc)
    return check_counts(bench_glb.counts(doc), expected) + check_bounds(low, high, expected)


def sha256_file(path):
    """Return the SHA-256 of a file as lower-case hex, read in 1 MiB blocks."""
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()
