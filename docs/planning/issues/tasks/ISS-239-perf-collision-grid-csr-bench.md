---
id: ISS-239
type: task
title: "CSR collision grid bench against the HashMap grid"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0196
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# ISS-239: CSR collision grid bench against the HashMap grid

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0196](../../../src/roadmap/phase-20/M-0196.md) (phase 20) |
| **Status** | open: not Ready. Measure first; the 1.5× criterion decides |
| **Area** | performance, collision |

## Summary

[ISS-173](ISS-173-perf-n9-class-collision-grids.md) asks whether a static CSR grid is at least 1.5× faster per query than the current `HashMap<(i32, i32), Vec<(K, Obb)>>` grid (`crates/opts-collision/src/grid.rs:10-12`) at 10k static boxes. The desk note (`docs/dev/research/iss162-178-sim-data-structures-2026-12-23.md`, section 5.4) defines the bench. No bench exists yet.

## Acceptance criteria

- Add `crates/opts-benchmark/benches/collision_grid.rs` with a `[[bench]]` entry. The CSR prototype lives in the bench file, not in `opts-collision`.
- 10k boxes, fixed seed, 16 m cells, half-extents 1 to 4 m. Queries at radius 0.5 m (ground probe) and 3 m (contact).
- Assert that both grids return the same sorted, deduplicated set for each query.
- Record the CSR build and the `ColliderGrid::insert` loop for 1k and 10k boxes (rebuild cost per tile load).
- Decision: CSR is a go only at a query speed-up of at least 1.5× with identical results.

## Clean-room note

Synthetic boxes only. No OMSI asset is read (ADR-0002).
