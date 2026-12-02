# ISS-130: Texchange masters (`[newtexchangemaster]`) are not resolved, so their swaps fall back to the material colour

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-130 (first-run log review, 2026-12-02) |
| **Severity** | minor (visual; the meshes load with the material colour) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open |

## Problem

A vehicle model names a texture in `[matl_change]` (for example `SD80_02_texchange.bmp`, `linienband1.bmp`, `zielband2.bmp`). For a texchange master, that name is not a file. It is defined in a `chtex` configuration (`[newtexchangemaster]` with a variable name and `[entries]`), and the variable picks the entry shown. OPTS looks the name up as a file, does not find it, and logs `texture not found`.

Evidence and classification: [decision 0041](../../decisions/0041-missing-texture-texchange-masters.md). Examples are in `Vehicles/MAN_SD200/Texture/chtex_SD.cfg` and `Vehicles/Anzeigen/Rollband_SD79/chtex_rollband.cfg` of the OMSI 2 install.

## Proposed approach (not started)

1. Read the `[texchanges]` block of a model and the `chtex` file it names (path relative to the model).
2. Map the master name to its entries; select the entry by the variable's value (the rule and the default are not in the docs yet; first record them in `docs/src/formats/text/` from the install's files, in our own words).
3. Feed the chosen entry through the normal texture lookup.

Until then the `texture not found` error for these names is expected.
