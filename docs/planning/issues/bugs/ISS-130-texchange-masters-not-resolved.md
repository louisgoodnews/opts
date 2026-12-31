---
id: ISS-130
type: bug
title: "Texchange masters (`[newtexchangemaster]`) were not resolved, so their swaps fell back to the material colour"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: M-0120
epic: null
blocked_by: []
relates_to: []
commits: [5599cbf4]
labels: []
created: 2026-12-02
updated: 2026-12-25
---

# ISS-130: Texchange masters (`[newtexchangemaster]`) were not resolved, so their swaps fell back to the material colour

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-130 (first-run log review, 2026-12-02) |
| **Severity** | minor (visual; the meshes load with the material colour) |
| **Milestone** | [M-0120](../../../src/roadmap/phase-12/M-0120.md) (Material Overlays and Light Maps); owner to confirm, decision [0046](../../../decisions/0046-texchange-default-entry.md) |
| **Status** | in progress: default entry resolved (`5599cbf4`); variable-driven selection open |

## Problem

A vehicle model names a texture in `[matl_change]` (for example `SD80_02_texchange.bmp`, `linienband1.bmp`). For a texchange master, that name is not a file. It is defined in a `chtex` file (`[newtexchangemaster]` with a variable name and `[entries]`), and the variable picks the entry shown. OPTS looked the name up as a file, did not find it, and logged `texture not found`.

Evidence and classification: [decision 0041](../../../decisions/0041-missing-texture-texchange-masters.md). Its `zielband1` classification is corrected by [decision 0046](../../../decisions/0046-texchange-default-entry.md) (not a master; missing install content). `zielband2` is missing install content, unchanged.

Format: [texchange.md](../../../src/formats/text/texchange.md).

## Done (on `agent/iss-130-texchange`)

1. `opts-omsi-vehicles`: `parse_texchange` and `texchange_defaults` (the `chtex` format); `[texchanges]` recorded on the model config (`ModelConfig::texchanges`).
2. `opts-world-load`: each vehicle load reads its `[texchanges]` files and fills `ContentCache::texchange` (master → default entry).
3. `opts-bevy`: a master name with no file of its own resolves to its entry 0 before the colour fallback; a real file with the master's name wins; a missing entry is reported under the master's name and does not panic.
4. Tests: `crates/opts-bevy/tests/texchange_master.rs` (synthetic fixtures under `CARGO_TARGET_TMPDIR`).

Rule: entry 0 (the first entry) when no variable value is in scope, decision 0046.

## Open

- Variable-driven selection: every master shows entry 0 at all times. The value-to-entry mapping for values 1 and up is not verified (`texchange.md`, Selection).
- Owner decision: milestone (proposed M-0120).
