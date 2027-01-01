#!/usr/bin/env python3
"""Reads a binary glTF 2.0 file (.glb) with the standard library: header, JSON chunk, counts, bounds.

This is the counts and bounds reader of strategy 206, section 4.5 (V2, V3). It checks the container
layout only. The Khronos validator (V1) is a separate module (OPTS-209). No Blender needed.
"""
import json
import struct
from pathlib import Path

MAGIC = b"glTF"
JSON_CHUNK = 0x4E4F534A  # "JSON" as a little-endian uint32
TRIANGLES_MODE = 4


class GlbError(ValueError):
    """The file is not a readable glTF 2.0 binary container."""


def parse_glb(data):
    """Return the JSON document of a .glb given as bytes; raises GlbError when the layout is wrong."""
    if len(data) < 20:
        raise GlbError("file is shorter than the header and the first chunk header")
    magic, version, length = struct.unpack_from("<4sII", data, 0)
    if magic != MAGIC:
        raise GlbError("magic is not glTF")
    if version != 2:
        raise GlbError(f"version is {version}, expected 2")
    if length != len(data):
        raise GlbError(f"header length {length} does not match file size {len(data)}")
    chunk_length, chunk_type = struct.unpack_from("<II", data, 12)
    if chunk_type != JSON_CHUNK:
        raise GlbError("first chunk is not JSON")
    if 20 + chunk_length > len(data):
        raise GlbError("JSON chunk runs past the end of the file")
    try:
        doc = json.loads(data[20:20 + chunk_length].decode("utf-8"))
    except (UnicodeDecodeError, ValueError) as error:
        raise GlbError(f"JSON chunk does not parse: {error}") from error
    if not isinstance(doc, dict):
        raise GlbError("JSON chunk is not an object")
    return doc


def read_glb(path):
    """Read the .glb at `path` and return its JSON document."""
    return parse_glb(Path(path).read_bytes())


def _primitives(doc):
    """Return every mesh primitive of the document, in file order."""
    primitives = [p for mesh in doc.get("meshes", []) for p in mesh.get("primitives", [])]
    if not primitives:
        raise GlbError("no mesh primitives")
    return primitives


def _accessor(doc, index):
    """Return accessor `index`; raises GlbError when it does not exist."""
    accessors = doc.get("accessors", [])
    if not isinstance(index, int) or not 0 <= index < len(accessors):
        raise GlbError(f"accessor {index} does not exist")
    return accessors[index]


def _position(doc, primitive):
    """Return the POSITION accessor of a primitive."""
    if "POSITION" not in primitive.get("attributes", {}):
        raise GlbError("primitive has no POSITION attribute")
    return _accessor(doc, primitive["attributes"]["POSITION"])


def counts(doc):
    """Return vertices, triangles and material slots (materials used) over all primitives."""
    vertices = triangles = 0
    materials = set()
    for primitive in _primitives(doc):
        if primitive.get("mode", TRIANGLES_MODE) != TRIANGLES_MODE:
            raise GlbError("a primitive is not a triangle list")
        vertex_count = _position(doc, primitive)["count"]
        index_count = _accessor(doc, primitive["indices"])["count"] if "indices" in primitive else vertex_count
        vertices += vertex_count
        triangles += index_count // 3
        if "material" in primitive:
            materials.add(primitive["material"])
    return {"vertices": vertices, "triangles": triangles, "material_slots": len(materials)}


def bounds(doc):
    """Return (lowest, highest) corners over all POSITION accessors, from their min and max."""
    lows, highs = [], []
    for primitive in _primitives(doc):
        accessor = _position(doc, primitive)
        if "min" not in accessor or "max" not in accessor:
            raise GlbError("a POSITION accessor has no min or max")
        lows.append(accessor["min"])
        highs.append(accessor["max"])
    low = [min(corner[axis] for corner in lows) for axis in range(3)]
    high = [max(corner[axis] for corner in highs) for axis in range(3)]
    return low, high
