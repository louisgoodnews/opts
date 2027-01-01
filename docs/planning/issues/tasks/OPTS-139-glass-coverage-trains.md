---
id: OPTS-139
type: task
title: "Glass copies on trains"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0176
epic: null
blocked_by: []
relates_to: [OPTS-142]
commits: [504cff2f, deb4c66f]
labels: []
created: 2026-12-04
updated: 2026-12-25
---

# OPTS-139: Glass copies on trains

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-139 (Epic 3 of [M-0176](../../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | done: train paths receive the glass store (`504cff2f`), run-time exclusion pinned by tests (`deb4c66f`); the train visual check is OPTS-142 |

## Goal

Trains load through `rail/ai/train.rs` and `scheduled/spawn/train.rs` with `None` for the glass store.

## Story 3.1: pass the store to trains

- [x] Add the glass store to `SpawnAssets` (`rail/ai/types.rs`) and `TrainAssetsParams` (`rail/scheduled/types.rs`), and pass it at the two train call sites. Done: `SpawnAssets` is the shared segment-store alias; the rail AI spawn (`rail/ai/spawn.rs`, `AiAssets`) and the scheduled trains (`rail/scheduled.rs`) pass the store to `build_train`. Clippy clean; 112 world-load tests pass.
- [x] Check which train parts are runtime-edited (alpha, light map) and keep those on the standard material. Verified by: the exclusion list in a unit test. Done: trains share the vehicle rule (`glass_copy_of`), now `is_runtime_edited` with five unit tests (alpha, free texture and rendered text excluded; light map not excluded, OPTS-142).

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss139-2026-12-24.md)

Both train paths receive the glass store and the run-time exclusion rule is pinned by five unit tests; which train parts are actually edited, and the train visual check (OPTS-142), are not verified.
