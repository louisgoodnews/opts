#!/usr/bin/env python3
"""Check committed glTF fixtures: Khronos validator, counts and bounds (OPTS-209, strategy 206, 4.5).

Rules, named in every error:

* V1, validity: the file is a readable GLB, and the Khronos glTF-Validator (npm package
  `gltf-validator`, run through Node.js) reports no error.
* V2, counts: vertices, triangles and material slots equal `expected.json`. Each node of the
  default scene counts its mesh, so a shared mesh counts once per use.
* V3, units and pivot: the lowest y is 0 and the footprint (x by z) is `length_m` by `depth_m`,
  each within 1 mm.

A fixture is a folder under `assets/test/` with one `.glb` and an `expected.json` holding the keys
of `EXPECTED_KEYS`. V2 and V3 read the JSON chunk only (standard library), and take the bounds
from the `min` and `max` of the position accessors; V1 is what proves those match the data.

    python3 scripts/asset_check.py counts       V2 and V3 on the fixtures, and the negative self-check
    python3 scripts/asset_check.py validator    V1 on the fixtures and on a broken file

Exit codes: 0 pass, 1 a rule failed, 77 the validator cannot run here (`validator` only).
"""
import json
import re
import shutil
import struct
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "assets" / "test"
# Any Node.js at or above this is accepted (decision D4; the floor is decision 0097, OPTS-209 Q1).
MIN_NODE = (22, 0, 0)
# The Khronos validator is pinned here, not in a lockfile: the runner refuses any other version.
GLTF_VALIDATOR_VERSION = "2.0.0-dev.3.10"
# Integrity (decision 0097, OPTS-209 Q2): SHA-256 of the files that `require` loads, taken from the
# registry tarball whose sha512 is odJ4k0tRkGXiDGn78yDBg+fBbAIvBnXxh3RwAta0emSxGtyagFE8B4xELB1oYe3S
# 5RD8Ci3uZAsZaascH2LAEQ== (registry.npmjs.org, dist.integrity).
GLTF_VALIDATOR_SHA256 = {
    "index.js": "78deff9ea85743e86461c2d14fae76e7fc3ca0432e652f62948066b55fa16f0d",
    "gltf_validator.dart.js": "b73a7b2d455ac217567725138b46d826a13d7d1bb0c88c15f7c571bfb349298c",
}
TOLERANCE_M = 0.001
TIMEOUT_SECONDS = 60
SKIP = 77
COUNT_KEYS = ("vertices", "triangles", "material_slots")
EXPECTED_KEYS = (*COUNT_KEYS, "length_m", "depth_m")
IDENTITY = ((1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1))
_GLB_MAGIC, _JSON_CHUNK = 0x46546C67, 0x4E4F534A
# Reads one file (argv 1), checks the pinned version (argv 2) and file hashes (argv 3) before the
# package runs, prints the errors of the validator as JSON; exit 77 when the package is missing.
_RUNNER = """
const fs = require('fs'), path = require('path'), crypto = require('crypto');
let dir, version;
try {
  const manifest = require.resolve('gltf-validator/package.json');
  dir = path.dirname(manifest);
  version = require(manifest).version;
} catch (e) { process.exit(77); }
const refuse = (why) => {
  console.log(JSON.stringify({ count: 1, errors: [why] }));
  process.exit(1);
};
if (version !== process.argv[2]) refuse(`pinned gltf-validator ${process.argv[2]}, found ${version}`);
for (const [name, want] of Object.entries(JSON.parse(process.argv[3]))) {
  let got;
  try { got = crypto.createHash('sha256').update(fs.readFileSync(path.join(dir, name))).digest('hex'); }
  catch (e) { refuse(`gltf-validator file ${name} is not readable`); }
  if (got !== want) refuse(`gltf-validator file ${name} does not match the pinned SHA-256`);
}
const validator = require(dir);
const bytes = new Uint8Array(fs.readFileSync(process.argv[1]));
validator.validateBytes(bytes).then((report) => {
  const errors = report.issues.messages.filter((m) => m.severity === 0);
  console.log(JSON.stringify({ count: report.issues.numErrors,
    errors: errors.slice(0, 10).map((m) => `${m.code} ${m.pointer || ''}: ${m.message}`) }));
}).catch((e) => { console.log(JSON.stringify({ count: 1, errors: [String(e)] })); });
"""


class Unavailable(Exception):
    """The Khronos validator cannot run on this machine; the message says why."""


def read_gltf(data):
    """Return the JSON document of the GLB bytes; raise ValueError when the container is broken."""
    if len(data) < 20:
        raise ValueError("shorter than a GLB header")
    magic, version, length, chunk_length, chunk_type = struct.unpack_from("<5I", data)
    if magic != _GLB_MAGIC or version != 2:
        raise ValueError("not a glTF 2.0 binary file")
    if length != len(data) or 20 + chunk_length > length:
        raise ValueError("the lengths in the header do not match the file")
    if chunk_type != _JSON_CHUNK:
        raise ValueError("the first chunk is not JSON")
    gltf = json.loads(data[20:20 + chunk_length].decode("utf-8"))
    if not isinstance(gltf, dict):
        raise ValueError("the JSON chunk is not an object")
    return gltf


def _multiply(a, b):
    return tuple(tuple(sum(a[r][k] * b[k][c] for k in range(4)) for c in range(4)) for r in range(4))


def _local_matrix(node):
    """The row-major transform of a node, from `matrix` or from translation, rotation and scale."""
    if "matrix" in node:
        return tuple(tuple(node["matrix"][c * 4 + r] for c in range(4)) for r in range(4))
    t = node.get("translation", (0, 0, 0))
    s = node.get("scale", (1, 1, 1))
    x, y, z, w = node.get("rotation", (0, 0, 0, 1))
    rotation = ((1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)),
                (2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)),
                (2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)))
    rows = [(*(rotation[r][c] * s[c] for c in range(3)), t[r]) for r in range(3)]
    return (*rows, (0, 0, 0, 1))


def _placed_meshes(gltf):
    """Yield `(mesh, world_matrix)` for every node of the default scene that has a mesh."""
    nodes = gltf["nodes"]
    stack = [(index, IDENTITY) for index in gltf["scenes"][gltf.get("scene", 0)]["nodes"]]
    seen = set()
    while stack:
        index, parent = stack.pop()
        if index in seen:
            raise ValueError("a node is used twice in the scene graph")
        seen.add(index)
        node = nodes[index]
        world = _multiply(parent, _local_matrix(node))
        if "mesh" in node:
            yield gltf["meshes"][node["mesh"]], world
        stack += [(child, world) for child in node.get("children", ())]


def _triangles(primitive, gltf, vertices):
    mode = primitive.get("mode", 4)
    count = gltf["accessors"][primitive["indices"]]["count"] if "indices" in primitive else vertices
    if mode == 4:
        return count // 3
    return max(count - 2, 0) if mode in (5, 6) else 0


def measure(gltf):
    """Return the counts of the scene and its bounding box as `min` and `max` in metres."""
    totals = {"vertices": 0, "triangles": 0}
    materials, corners = set(), []
    for mesh, world in _placed_meshes(gltf):
        for primitive in mesh["primitives"]:
            position = gltf["accessors"][primitive["attributes"]["POSITION"]]
            totals["vertices"] += position["count"]
            totals["triangles"] += _triangles(primitive, gltf, position["count"])
            if "material" in primitive:
                materials.add(primitive["material"])
            ends = (position["min"], position["max"])
            for corner in ((ends[i][0], ends[j][1], ends[k][2], 1)
                           for i in (0, 1) for j in (0, 1) for k in (0, 1)):
                corners.append([sum(world[r][c] * corner[c] for c in range(4)) for r in range(3)])
    if not corners:
        raise ValueError("the scene has no mesh")
    return {**totals, "material_slots": len(materials),
            "min": [min(axis) for axis in zip(*corners)],
            "max": [max(axis) for axis in zip(*corners)]}


def _is_number(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def check_glb(data, expected):
    """Return the V1 (container), V2 and V3 problems of the GLB bytes against `expected`."""
    if not isinstance(expected, dict) or not all(_is_number(expected.get(k)) for k in EXPECTED_KEYS):
        return [f"expected.json: needs the numbers {', '.join(EXPECTED_KEYS)}"]
    try:
        found = measure(read_gltf(data))
    except (ValueError, KeyError, IndexError, TypeError, AttributeError, RecursionError) as error:
        return [f"V1: not a readable GLB ({type(error).__name__}: {error})"]
    problems = [f"V2: {key} is {found[key]}, expected {expected[key]}"
                for key in COUNT_KEYS if found[key] != expected[key]]
    low, high = found["min"], found["max"]
    for name, value, want in (("lowest y", low[1], 0.0),
                              ("length (x)", high[0] - low[0], expected["length_m"]),
                              ("depth (z)", high[2] - low[2], expected["depth_m"])):
        if not abs(value - want) <= TOLERANCE_M:
            problems.append(f"V3: {name} is {value:.4f} m, expected {want} m")
    return problems


def node_executable():
    """Return the `node` to use; raise Unavailable when it is missing or older than MIN_NODE."""
    node = shutil.which("node")
    if not node:
        raise Unavailable("node is not installed")
    try:
        done = subprocess.run([node, "--version"], capture_output=True, text=True, check=False,
                              timeout=TIMEOUT_SECONDS)
    except (OSError, subprocess.TimeoutExpired):
        raise Unavailable("node --version did not run") from None
    match = re.match(r"v(\d+)\.(\d+)\.(\d+)", done.stdout)
    floor = ".".join(map(str, MIN_NODE))
    if not match or tuple(map(int, match.groups())) < MIN_NODE:
        raise Unavailable(f"Node.js {done.stdout.strip() or '?'} found, need >= {floor}")
    return node


def khronos_errors(path, node):
    """Return the V1 problems the Khronos validator reports for one file."""
    try:
        done = subprocess.run([node, "-e", _RUNNER, str(path), GLTF_VALIDATOR_VERSION,
                               json.dumps(GLTF_VALIDATOR_SHA256)],
                              capture_output=True, text=True,
                              encoding="utf-8", errors="replace", check=False, cwd=ROOT,
                              timeout=TIMEOUT_SECONDS)
    except subprocess.TimeoutExpired:
        return [f"V1: the validator did not finish in {TIMEOUT_SECONDS} s"]
    if done.returncode == SKIP:
        raise Unavailable(f"the npm package gltf-validator {GLTF_VALIDATOR_VERSION} is not installed "
                          "(set NODE_PATH or run `npm install --no-save "
                          f"gltf-validator@{GLTF_VALIDATOR_VERSION}` in the repository)")
    try:
        report = json.loads(done.stdout)
        if done.returncode == 0 and report["count"] == 0:
            return []
        return [f"V1: {report['count']} validator error(s)", *(f"V1: {e}" for e in report["errors"])]
    except (ValueError, KeyError, TypeError):
        return [f"V1: the validator gave no report (exit code {done.returncode}) {done.stderr[-300:]}"]


def fixtures(root):
    """Return `(folders, problems)`: fixture folders and folders that are only half a fixture."""
    found, problems = [], []
    root = Path(root)
    for folder in sorted({p.parent for p in [*root.rglob("*.glb"), *root.rglob("expected.json")]}):
        if (folder / "expected.json").is_file() and len(list(folder.glob("*.glb"))) == 1:
            found.append(folder)
        else:
            problems.append(f"{folder.name}: a fixture is one .glb with one expected.json")
    return found, problems


def sample_glb(scale=1.0):
    """A minimal GLB of one 2.0 by 0.5 m triangle pair on the ground, for the negative checks."""
    gltf = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}],
            "nodes": [{"mesh": 0, "scale": [scale] * 3}], "materials": [{}],
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}],
            "buffers": [{"byteLength": 72}], "bufferViews": [{"buffer": 0, "byteLength": 72}],
            "accessors": [{"bufferView": 0, "componentType": 5126, "count": 6, "type": "VEC3",
                           "min": [-1.0, 0.0, -0.25], "max": [1.0, 0.0, 0.25]}]}
    a, b, c, d = (-1, 0, -0.25), (-1, 0, 0.25), (1, 0, 0.25), (1, 0, -0.25)
    binary = struct.pack("<18f", *a, *b, *c, *a, *c, *d)
    text = json.dumps(gltf).encode("utf-8")
    text += b" " * (-len(text) % 4)
    chunks = (struct.pack("<2I", len(text), _JSON_CHUNK) + text
              + struct.pack("<2I", len(binary), 0x004E4942) + binary)
    return struct.pack("<3I", _GLB_MAGIC, 2, 12 + len(chunks)) + chunks


SAMPLE_EXPECTED = {"vertices": 6, "triangles": 2, "material_slots": 1,
                   "length_m": 2.0, "depth_m": 0.5}


def check_counts(root):
    """V2 and V3 on the fixtures below `root`, after proving that bad input is rejected."""
    problems = []
    for data, rule in ((sample_glb()[:-4], "V1:"), (sample_glb(scale=100), "V3:")):
        if not any(p.startswith(rule) for p in check_glb(data, SAMPLE_EXPECTED)):
            problems.append(f"self-check: a bad file passed rule {rule[:-1]}")
    folders, half = fixtures(root)
    problems += half
    for folder in folders:
        data = next(folder.glob("*.glb")).read_bytes()
        try:
            expected = json.loads((folder / "expected.json").read_text(encoding="utf-8"))
        except ValueError as error:
            problems.append(f"{folder.name}: expected.json: {error}")
            continue
        problems += [f"{folder.name}: {p}" for p in check_glb(data, expected)]
    print(f"V2 and V3 checked on {len(folders)} fixture(s) under {Path(root).name}/")
    return problems


def check_validator(root):
    """V1 on the fixtures below `root`, after proving that the validator rejects a broken file."""
    node = node_executable()
    scratch = ROOT / "target" / "asset-check"
    scratch.mkdir(parents=True, exist_ok=True)
    broken = scratch / "broken.glb"
    broken.write_bytes(sample_glb()[:-4])
    problems = [] if khronos_errors(broken, node) else ["self-check: a broken file passed V1"]
    folders, _ = fixtures(root)
    for folder in folders:
        problems += [f"{folder.name}: {p}" for p in khronos_errors(next(folder.glob("*.glb")), node)]
    print(f"V1 checked on {len(folders)} fixture(s) under {Path(root).name}/")
    return problems


def main(argv, root=FIXTURES):
    """Run one of the two checks; return the process exit code."""
    checks = {"counts": check_counts, "validator": check_validator}
    if len(argv) != 1 or argv[0] not in checks:
        print("usage: asset_check.py counts|validator", file=sys.stderr)
        return 2
    try:
        problems = checks[argv[0]](root)
    except Unavailable as error:
        print(error)
        return SKIP
    for problem in problems:
        print(f"asset error: {problem}")
    return 1 if problems else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
