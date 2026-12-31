# Topic: validation rules

Source: `scripts/asset_check.py` (rules V1 to V3), `docs/src/editor/validation.md`, and
strategy 206 section 4.5. Rule codes are named in every error message.

| Rule | What it checks | How |
| :--- | :--- | :--- |
| V1 validity | The file is a readable GLB and the Khronos glTF-Validator reports no error | Node.js with the npm package `gltf-validator`; any Node at or above the stated minimum |
| V2 counts | Vertices, triangles and material slots equal `expected.json` exactly | Reads the JSON chunk with the standard library. A shared mesh counts once per use |
| V3 units and pivot | Lowest y is 0; footprint (x by z) equals `length_m` by `depth_m` | Each within 1 mm |

## Exit codes

- 0: the rule passed.
- 1: a rule failed. The message names the rule and the value found.
- 77: the validator cannot run on this machine. The check is skipped, and the skip names the
  reason. With `--strict` a skip fails the run.

## Negative cases

A broken file must fail V1. A bench built at 100 times its scale must fail V3. Both must name
the rule that failed.

## Not yet covered

- The OPTS importer rules (V4) come later. They include a triangle budget per object class,
  which the reports do not give.
