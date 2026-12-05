# ISS-144: Scenery light maps on glass parts: check the exclusion

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0176](../../src/roadmap/phase-12/M-0176.md) |
| **Status** | open, 2026-12-04 |

## Problem

Scenery parts with light maps (`light_variable`) keep the standard material (ISS-140 exclusion). The scenery light-map systems were not traced, so it is not known whether a glass copy could ever miss a light-map change.

## Story 4.1: trace the scenery light-map systems

- [ ] Find the systems that edit scenery light maps and their material queries. Verified by: a list in this issue with file and line.
- [ ] Decide whether the exclusion stays. Verified by: a decision in `docs/decisions/`.

## Done when

- All stories above are checked, the owner has looked, and the gates pass.
