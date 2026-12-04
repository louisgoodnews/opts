# ISS-137: Pool the glass copies per base material

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-137 (Epic 1 of [M-0176](../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../src/roadmap/phase-12/M-0176.md) |
| **Status** | proposed 2026-12-04 |

## Goal

Each glass part currently adds a new copy to the glass store (`glass_copy_of` has no cache), so respawns and tile reloads accumulate assets.

## Story 1.1: the pool

- [ ] Add a pool in the glass copy module, keyed by the base material id, returning the existing copy handle. Verified by: a unit test that two parts with the same base get one handle.
- [ ] Keep the registry link (`register_extension`) on the first copy only. Verified by: the glass tests stay green.

## Done when

- All stories above are checked, and the gates pass.
