# ISS-139: Glass copies on trains

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-139 (Epic 3 of [M-0176](../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../src/roadmap/phase-12/M-0176.md) |
| **Status** | proposed 2026-12-04 |

## Goal

Trains load through `rail/ai/train.rs` and `scheduled/spawn/train.rs` with `None` for the glass store.

## Story 3.1: pass the store to trains

- [ ] Add the glass store to `SpawnAssets` (`rail/ai/types.rs`) and `TrainAssetsParams` (`rail/scheduled/types.rs`), and pass it at the two train call sites. Verified by: compile and the rail tests.
- [ ] Check which train parts are runtime-edited (alpha, light map) and keep those on the standard material. Verified by: the exclusion list in a unit test.

## Done when

- All stories above are checked, and the gates pass.
