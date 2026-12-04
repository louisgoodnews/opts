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

- [x] Add the glass store to `SpawnAssets` (`rail/ai/types.rs`) and `TrainAssetsParams` (`rail/scheduled/types.rs`), and pass it at the two train call sites. Done: `SpawnAssets` is the shared segment-store alias; the rail AI spawn (`rail/ai/spawn.rs`, `AiAssets`) and the scheduled trains (`rail/scheduled.rs`) pass the store to `build_train`. Clippy clean; 112 world-load tests pass.
- [ ] Check which train parts are runtime-edited (alpha, light map) and keep those on the standard material. Verified by: the exclusion list in a unit test. Open: the exclusion is the same as for vehicles (`glass_copy_of`); the train-specific check is not done yet.

## Done when

- All stories above are checked, and the gates pass.
