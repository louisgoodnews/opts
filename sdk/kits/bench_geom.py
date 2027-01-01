#!/usr/bin/env python3
"""Geometry of one static bench for the bench kit (OPTS-208, step 2). Plain Python, no Blender.

Units are metres. The spec is Y-up; the origin is at ground contact at the centre of the
footprint (strategy 206, section 4.3). The bench is two legs and `slats` boards, all axis-aligned
boxes. This module only computes numbers: the bpy side (sdk/kits/bench_bpy.py) turns them into
Blender meshes, and sdk/kits/bench_verify.py compares an export with them.
"""

LEG_WIDTH = 0.05
BOARD_THICKNESS = 0.04
GAP_FRACTION = 0.2  # the gap between two boards, as a share of one board's band
UNIT_TOLERANCE_M = 0.001  # V3: 1 mm (strategy 206, section 4.5)
OUTPUT_NAME = "bench.glb"
MESH_PREFIX = "bench"
VERTICES_PER_BOX = 24  # the glTF exporter writes one vertex per face corner (flat faces)
TRIANGLES_PER_BOX = 12
MATERIAL_SLOTS = 1

# Six quads per box, each wound counter-clockwise seen from outside. Indices refer to box_vertices.
_FACES = ((0, 1, 5, 4), (3, 7, 6, 2), (0, 3, 2, 1), (4, 5, 6, 7), (0, 4, 7, 3), (1, 2, 6, 5))


def box_vertices(lo, hi):
    """Return the eight corners of the box from corner `lo` to corner `hi` (Y-up)."""
    x0, y0, z0 = lo
    x1, y1, z1 = hi
    return [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0),
            (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]


def box_faces():
    """Return the six quad faces of a box from `box_vertices`, as tuples of vertex indices."""
    return list(_FACES)


def parts(spec):
    """Return (name, lo, hi) for the two legs and the slats, in build order. The spec must be valid."""
    length, depth, height = spec["length_m"], spec["depth_m"], spec["seat_height_m"]
    half_l, half_d = length / 2, depth / 2
    top = height - BOARD_THICKNESS
    result = [
        ("leg_left", (-half_l, 0.0, -half_d), (-half_l + LEG_WIDTH, top, half_d)),
        ("leg_right", (half_l - LEG_WIDTH, 0.0, -half_d), (half_l, top, half_d)),
    ]
    band = depth / spec["slats"]
    gap = band * GAP_FRACTION / 2
    for index in range(spec["slats"]):
        z0 = -half_d + index * band + gap
        z1 = -half_d + (index + 1) * band - gap
        result.append((f"slat_{index + 1:02d}", (-half_l, top, z0), (half_l, height, z1)))
    return result


def object_name(part_name):
    """Blender object and mesh name for one part, for example bench_leg_left."""
    return f"{MESH_PREFIX}_{part_name}"


def object_names(spec):
    """Blender object names of all parts of the spec, in build order."""
    return [object_name(name) for name, _, _ in parts(spec)]


def expected(spec):
    """Expected export values for the spec: counts, bounds and the box half-extents (D6)."""
    boxes = len(parts(spec))
    length, depth, height = spec["length_m"], spec["depth_m"], spec["seat_height_m"]
    return {
        "vertices": boxes * VERTICES_PER_BOX,
        "triangles": boxes * TRIANGLES_PER_BOX,
        "material_slots": MATERIAL_SLOTS,
        "min": [-length / 2, 0.0, -depth / 2],
        "max": [length / 2, height, depth / 2],
        "half_extents": [length / 2, height / 2, depth / 2],
    }


def to_blender_axes(vertices):
    """Map Y-up (x, y, z) to Blender's Z-up (x, -z, y). A rotation, so face winding is kept.

    The glTF exporter maps Blender (X, Y, Z) back to glTF (X, Z, -Y), so the export is Y-up again.
    """
    return [(x, -z, y) for x, y, z in vertices]
