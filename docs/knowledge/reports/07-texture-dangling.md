# Report 07: dangling bump-map and scenery texture references

| Metadata | Value |
| :--- | :--- |
| **Report** | Groups the dangling references of report [04](04-reference-graph.md) (Q-R02, Q-R09) |
| **Date** | Scan of 2026-11-29; written 2027-01-02 |
| **Ticket** | [OPTS-101](../../planning/issues/tasks/OPTS-101-dangling-bump-map-and-scenery-texture-references.md) |
| **Source** | [iss101-bumpmap-2026-11-29.md](../../dev/research/iss101-bumpmap-2026-11-29.md); the figures are copied from it, no new scan was run |

Report 04 is not edited. The scan scripts are scratch files on the machine of the scan and are **not committed**, so the run cannot be repeated from the repository.

## Scan commands

```
python3 -I /home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/work/iss101/index.py    # index of all 719,196 files (names only)
python3 -I /home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/work/iss101/collect.py  # [matl_bumpmap] in Vehicles\, [matl] in Sceneryobjects\
python3 -I /home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/work/iss101/analyze.py  # resolution, rule tests, classes
```

## Bump maps (`[matl_bumpmap]`, configs in `model\` folders)

Spec folder: the vehicle's `Texture\` folder. Totals reproduce report 04: 9,574 references, 3,507 resolved (36.6 %), 6,067 dangling.

| Class (priority order) | Count | Share of dangling | Test |
| :--- | ---: | ---: | :--- |
| a. suffix or extension rule (stem with `dds`/`bmp`/`tga`/`png`/`jpg`, or a known suffix stripped) | 138 | 2.3 % | 126 are `.bmp` to `.dds`; 12 are suffix strips |
| b. sibling folder: the name exists in another vehicle's folder under `Vehicles\` | 5,829 | 96.1 % | 3 names: `sd80_bump.bmp` 5,725; `bump.bmp` 93; `bump.dds` 11 |
| c. stem absent from the whole install (any extension) | 100 | 1.6 % | e.g. `bumpmap_g_main.jpg` |
| d. other | 0 | 0 | |

Rule test on the 6,067 dangling names: the folder rule "any file under `Vehicles\`" resolves 5,955 (98.2 %). The `.bmp` to `.dds` rule resolves 126. The vehicle's own sub-folders resolve none.

The dominant name is `sd80_bump.bmp`: 5,725 references (94.4 % of the dangling group). The name exists in 37 files in other folders (vehicle and scenery `texture` folders). None of them is in the referencing vehicle's own tree. The largest group is the Citybus 530 pair (`Citybus 530 Facelift by Kajosoft` 2,894 references, `Citybus 530 by Kajosoft` 2,178), and `Citybus 628c 628g LF by Kajosoft` adds 300. Together these hold 5,372 of the 5,725 `sd80_bump.bmp` references. Other vehicles that use the name each hold a few hundred or fewer. The Citybus folders have their own `Texture\` tree with sub-folders (`common`, `gelenk_*`). None of the `sd80` copies is in those sub-folders.

By vehicle family, the three Citybus folders named above hold 5,372 of the 5,725 `sd80_bump.bmp` references (2,894, 2,178 and 300).

## Scenery `[matl]` (29,961 references, 4,040 distinct names)

Spec folders: object `texture\`, pack `texture\`, global `Texture\`.

| Step | Count | Share | Note |
| :--- | ---: | ---: | :--- |
| Resolved in the three folders (exact name, case-insensitive) | 27,098 | 90.4 % | Report 04 gives 24,687 (82.4 %). Not reproduced; see section 4. |
| Dangling | 2,863 | 9.6 % | |

Dangling classes (priority order):

| Class | Count | Test |
| :--- | ---: | :--- |
| e. runtime text (`textfeld*`, leading `\`) | 630 | Code skips these (`texture_load.rs:140-147`). OMSI's log names `textfeld.bmp` as missing 31 times (section 3). |
| a. suffix or extension rule | 1,039 | 289 are `.bmp` to `.dds` (T204); 750 are other extension swaps, which OPTS does and the spec does not list |
| b. sibling or own-pack folder | 265 | Name exists in the object's pack tree |
| c. stem absent from the install | 318 | No file of this stem in any folder |
| d. other | 611 | Name exists elsewhere in the install (for example under `Vehicles\`), outside the pack |

Rule test on the 2,863 dangling: `.bmp` to `.dds` resolves 289; any extension swap resolves 1,036; the pack folder resolves 487 (by the rule test) and 265 as a class; 1,299 have a file of the same name somewhere in the install.

Folder-variant check (dangling counts): object + pack + global 2,863 (the scan rule); object + global 2,984; object only 3,000. The code's list is object + map + global, which the scan cannot test without linking each `.sco` to its tile.

## Outcome

- **Bump maps:** the 6,067 names are recorded as dangling `[C]`. What OMSI does with them is ❓ (Q-R02, Q-R02b stay open, 6,067 remaining).
- **Scenery `[matl]`:** 2,863 of 29,961 (9.6 %) are dangling `[C]`. Report 04's 5,274 is a discrepancy (Q-R09c): it is not reproduced. Q-R09 stays open with 2,863 remaining (1,039 of them would resolve by an extension swap that OPTS does).
- A run of the game with our own fixtures would close Q-R02, Q-R02b and Q-R09 ([decision 0095](../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md), OPTS-101 Q3, open).
