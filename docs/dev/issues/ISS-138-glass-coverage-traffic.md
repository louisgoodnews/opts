# ISS-138: Glass copies on traffic vehicles

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-138 (Epic 2 of [M-0176](../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../src/roadmap/phase-12/M-0176.md) |
| **Status** | proposed 2026-12-04 |

## Goal

AI traffic vehicles load through the segment path with `None` for the glass store (`traffic/spawn/models.rs`).

## Story 2.1: pass the store to traffic

- [x] Add the glass store to the traffic spawn tuple (`traffic/spawn/params.rs`) and pass it at `traffic/spawn/models.rs` (no new top-level system parameter). Done: the store goes through `SpawnStores`, `spawn.rs`, `place.rs` (`finish_spawn`) and `models.rs` (`build_unit_models`), as `crate::stores::SegmentStores`; clippy clean; 112 world-load tests pass.
- [ ] Check the names of glass parts on traffic vehicles against `is_glass_name`. Verified by: a list recorded in this issue.

## Story 2.2: check traffic

- [ ] Visual check: a traffic bus 20 to 30 m in front, AO on and off, windows cropped (ISS-140).

## Done when

- All stories above are checked, and the gates pass.
