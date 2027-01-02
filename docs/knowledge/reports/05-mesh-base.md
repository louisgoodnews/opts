# Report 05: base folder of `[mesh]` in vehicle configs

| Metadata | Value |
| :--- | :--- |
| **Report** | Per-family counts behind the `[mesh]` base rule; answers report [04](04-reference-graph.md) Q-R01 as far as files can |
| **Date** | Scan of 2026-11-29; written 2027-01-02 |
| **Ticket** | [OPTS-099](../../planning/issues/tasks/OPTS-099-model-cfg-mesh-base-rule.md) |
| **Install** | `OMSI 2`, read-only, existence tests and counts only (ADR-0002) |
| **Source** | [iss099-mesh-base-2026-11-29.md](../../dev/research/iss099-mesh-base-2026-11-29.md); the figures below are copied from it, no new scan was run |

Report 04 is not edited.

## Rule

`[C]` The base is the config's own folder when it resolves every mesh; otherwise the vehicle's `model\` folder when it resolves strictly more meshes; ties go to the config folder. The install root is never a base. Accepted by [decision 0095](../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md) (OPTS-099 Q1). `opts-mesh-dir` (`mesh_base_dir`) implements it.

## Scan command

```
python3 -I ~/nvme2n1/Dokumente/opts-scratch/work/iss099/scan2.py   # output: out2.txt
python3 -I ~/nvme2n1/Dokumente/opts-scratch/work/iss099/scan3.py   # output: out3.txt
```

The two scripts are scratch files on the machine of the scan and are **not committed**, so the run cannot be repeated from the repository. The method: every `.cfg` under `Vehicles\` with at least one `[mesh]` line, each value tested for existence under the config folder, `model\` and the install root, case-insensitive.

## Install totals

| Measure | Count |
| :--- | ---: |
| Config files with `[mesh]` | 2,401 |
| Vehicle top-level folders checked | 505 |
| Mesh references | 352,723 |
| Resolve under the config folder | 333,221 (94.5 %) |
| Resolve under `model\` | 347,407 (98.5 %) |
| Resolve under the install root | 0 |
| Resolve under no base | 4,189 (1.2 %) |
| Resolve under the config folder only | 1,127 |
| Resolve under `model\` only | 15,313 |

**Install root is never a base.** No mesh resolves only from `OMSI 2\`, so the root is out.

**Report 04's percentages** (97.4 % config folder, 4.3 % `model\`) were per `model.cfg` on the 762,455-entry per-bus pass. They do not add up to 100 % because the two bases overlap and some references resolve under neither. This scan uses the same reference lines in a different pass, so the figures differ from report 04's.

## Families where the bases disagree

16 of the 505 vehicle folders disagree (the two bases resolve different sets of meshes, or different counts). Columns: `cfg` and `model` resolve counts, `none` unresolved under both, `cfg-only` and `model-only` references resolved by one base and not the other. Each row is a top-level folder and config kind (`model.cfg` or other `.cfg`).

**Folders where `model\` wins (6 folders):**

| Folder | Config kind | Configs | Refs | cfg | model | none | cfg-only | model-only |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `[SP] Studio Polygon Lite` | other | 19 | 8,644 | 0 | 8,625 | 19 | 0 | 8,625 |
| `MB_C2_EN_BVG` | other | 84 | 23,321 | 17,198 | 23,299 | 22 | 0 | 6,101 |
| `City_RegionBus_S200-series` | other | 13 | 7,419 | 6,908 | 7,419 | 0 | 0 | 511 |
| `Duesseldorf_ET422` | other | 14 | 80 | 45 | 76 | 4 | 0 | 31 |
| `Muenchen_ET423` | other | 14 | 79 | 44 | 79 | 0 | 0 | 35 |
| `Muenchen_R3.3_Wagen` | other | 8 | 44 | 34 | 44 | 0 | 0 | 10 |

**Folders where the config folder wins (10 folders):**

| Folder | Config kind | Configs | Refs | cfg | model | none | cfg-only | model-only |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `MÁV` | model.cfg | 46 | 96 | 96 | 0 | 0 | 96 | 0 |
| `MÁV` | other | 105 | 240 | 240 | 0 | 0 | 240 | 0 |
| `Bad_Huegelsdorf_KI_Fahrzeuge` | model.cfg | 16 | 195 | 195 | 0 | 0 | 195 | 0 |
| `Bad_Huegelsdorf_KI_Fahrzeuge` | other | 4 | 33 | 33 | 0 | 0 | 33 | 0 |
| `Bad_Huegelsdorf_Polizei` | model.cfg | 2 | 23 | 23 | 0 | 0 | 23 | 0 |
| `Halycon_AI_Pack_4` | model.cfg | 12 | 118 | 118 | 0 | 0 | 118 | 0 |
| `HOH_KI_Autos` | model.cfg | 12 | 95 | 95 | 0 | 0 | 95 | 0 |
| `HOH_KI_Autos` | other | 13 | 108 | 108 | 89 | 0 | 19 | 0 |
| `Muenchen_KI` | model.cfg | 14 | 119 | 119 | 0 | 0 | 119 | 0 |
| `Muenchen_KI` | other | 22 | 127 | 127 | 27 | 0 | 100 | 0 |
| `X10_BRT_KI` | model.cfg | 6 | 78 | 78 | 0 | 0 | 78 | 0 |
| `Ahlheim V5_Parkende Autos` | other | 3 | 6 | 6 | 0 | 0 | 6 | 0 |
| `Waldheini12` | other | 3 | 4 | 4 | 0 | 0 | 4 | 0 |
| `HB76_MAN_LionsCity` | other | 6 | 1,682 | 1,106 | 1,105 | 576 | 1 | 0 |

(The config-folder list has 14 rows over 10 folders; `HOH_KI_Autos`, `Muenchen_KI`, `MÁV` and `Bad_Huegelsdorf_KI_Fahrzeuge` each appear in two config kinds.)

The other 489 folders agree: both bases resolve the same meshes, usually all of them.

Notably, in 11 of the 20 rows `model\` resolves **zero** meshes that the config folder resolves (the config folder resolves all of them in each). A rule that tries `model\` first would break those rows, so the spec's `model\`-only rule is not supported for every family.

## Counter-examples named in the spec

| Counter-example | Configs | Refs | cfg | model | root | none | Result |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | :--- |
| Studio Polygon Lite (`[SP] Studio Polygon Lite`, `Model/Configuration Files/<variant>/`) | 19 | 8,644 | 0 (0 %) | 8,625 (99.8 %) | 0 | 19 | `model\` resolves nearly all; the config folder resolves none. |
| MB C2 BVG AI variants (`MB_C2_EN_BVG`, subfolders of `Model/`) | 84 | 23,321 | 17,198 (73.7 %) | 23,299 (99.9 %) | 0 | 22 | `model\` resolves nearly all; the config folder resolves about three quarters. |

Both counter-examples support the spec's `model\` base for their own families. They do not support it for the install as a whole.

## Q-R01

**Open. Blocked: needs a game run** (move one `.o3d` and observe whether OMSI loses the mesh; it also decides whether OMSI prefers the config folder on a tie). Remaining count: 4,189 references (1.2 % of 352,723) resolve under neither base and are recorded as dangling; whether OMSI finds them is ❓ (decision 0095, OPTS-099 Q3).
