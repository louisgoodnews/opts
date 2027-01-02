---
id: OPTS-130
type: bug
title: "Texchange masters (`[newtexchangemaster]`) were not resolved, so their swaps fell back to the material colour"
status: blocked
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
updated: 2027-01-02
---

# OPTS-130: Texchange masters (`[newtexchangemaster]`) were not resolved, so their swaps fell back to the material colour

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-130 (first-run log review, 2026-12-02) |
| **Severity** | minor (visual; the meshes load with the material colour) |
| **Milestone** | [M-0120](../../../src/roadmap/phase-12/M-0120.md) (Material Overlays and Light Maps); owner to confirm, decision [0046](../../../decisions/0046-texchange-default-entry.md) |
| **Status** | blocked: the mapping of values 1 and up must be confirmed from a vehicle script of the OMSI installation, which is not here |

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

## Decision brief (2026-12-31)

### Q1. How should the variable-driven selection of texchange masters work?

- **Options**
  - A. Keep entry 0 for every master (decision 0046). Benefit: matches the verified part; no risk of a wrong mapping. Cost: variant pictures never show. Risk: visible mismatch on vehicles with several liveries.
  - B. Implement the variable lookup now with values 1 and up. Benefit: correct pictures. Cost: the mapping of values 1 and up is unverified (`texchange.md`, Selection). Risk: wrong pictures if the mapping is wrong.
  - C. Verify the mapping first by reading the vehicle script that sets the variable (allowed for unit and logic, reported in own words, CLAUDE.md §8), then choose B. Cost: one reading pass. Risk: low.
- **Evidence:** `docs/decisions/0046-texchange-default-entry.md` (decided; the selection rule and the "values 1 and up not verified" note); `docs/src/formats/text/texchange.md` (exists; Selection section). Code pointers in the ticket (`opts-omsi-vehicles`, `opts-bevy`) were not re-checked.
- **Recommendation: C, then B only if the mapping is confirmed.** Keep A meanwhile.
- **If the owner defers:** every master shows entry 0; the visual gap stays, and the behaviour is documented.
- **Owner provides:** approval for the script reading under the clean-room rule, and a game check of one variant vehicle.

### Q2. Milestone for the ticket

- Decision 0046 assigns M-0120 and the ticket says "owner to confirm (proposed M-0120)".
- **Recommendation: confirm M-0120.** Alternative: a new milestone (more bookkeeping, no gain).
- **Owner provides:** a yes or no.

**Index hand-off:** Q1 (verify the mapping, then decide) and Q2 (confirm M-0120).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep entry 0 (decision 0046), and confirm the mapping from the vehicle script before any lookup is built; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: M-0120 stays the milestone; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, the mapping of values 1 and up must be confirmed from a vehicle script of the OMSI installation, which is not here. Checked: the default entry is on `master` (`5599cbf4`) and `texchange.md` still marks the mapping for values 1 and up as not verified. Decision 0099 (Q1) requires that confirmation from the vehicle script before any lookup is built; it needs the OMSI installation, and the result then a game check.
