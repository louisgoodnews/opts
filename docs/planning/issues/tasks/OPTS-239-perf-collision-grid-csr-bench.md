---
id: OPTS-239
type: task
title: "CSR collision grid bench against the HashMap grid"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0196
epic: null
blocked_by: []
relates_to: []
commits: [0381a56c, 26177e8d]
labels: []
created: 2026-12-27
updated: 2027-01-02
---

# OPTS-239: CSR collision grid bench against the HashMap grid

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0196](../../../src/roadmap/phase-20/M-0196.md) (phase 20) |
| **Status** | done 2027-01-02: decided in [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md) |
| **Area** | performance, collision |

## Summary

[OPTS-173](OPTS-173-perf-n9-class-collision-grids.md) asks whether a static CSR grid is at least 1.5× faster per query than the current `HashMap<(i32, i32), Vec<(K, Obb)>>` grid (`crates/opts-collision/src/grid.rs:10-12`) at 10k static boxes. The desk note (`docs/dev/research/iss162-178-sim-data-structures-2026-12-23.md`, section 5.4) defines the bench. No bench exists yet.

## Acceptance criteria

- Add `crates/opts-benchmark/benches/collision_grid.rs` with a `[[bench]]` entry. The CSR prototype lives in the bench file, not in `opts-collision`.
- 10k boxes, fixed seed, 16 m cells, half-extents 1 to 4 m. Queries at radius 0.5 m (ground probe) and 3 m (contact).
- Assert that both grids return the same sorted, deduplicated set for each query.
- Record the CSR build and the `ColliderGrid::insert` loop for 1k and 10k boxes (rebuild cost per tile load).
- Decision: CSR is a go only at a query speed-up of at least 1.5× with identical results.

## Measurement (2026-12-31)

Bench: `crates/opts-benchmark/benches/collision_grid.rs` (with `benches/collision_grid/csr.rs` and `fx_grid.rs`), run as
`cargo bench -p opts-benchmark --no-default-features --bench collision_grid`. Medians from Criterion, two runs held under
the build lock (run 1 and run 2). Per-query times below are the median of 10 000 queries divided by 10 000.

Variants:
- `hashmap_siphash`: `opts_collision::ColliderGrid`, `std::collections::HashMap` with the default hasher (SipHash-1-3).
- `hashmap_fx`: a bench-local copy of the same grid with a multiply-rotate (FxHash-style) hasher. Not in `opts-collision`.
- `csr`: the bench-local CSR grid over a fixed 64 × 64 cell domain (1 km), one index array and one offset array.

Query results (10 000 queries per radius, 8 425 hit a box at 0.5 m, 8 550 at 3 m): the three variants return identical
sorted, deduplicated sets for every query. The bench asserts this before it times anything.

| Radius | Variant | Run 1 median | Run 2 median | Speed-up vs SipHash (run 1 / run 2) |
| :--- | :--- | ---: | ---: | :--- |
| 0.5 m | `hashmap_siphash` | 1.463 ms (146 ns/query) | 1.462 ms | 1.00 |
| 0.5 m | `hashmap_fx` | 1.139 ms | 1.156 ms | 1.28 / 1.27 |
| 0.5 m | `csr` | 1.081 ms (108 ns/query) | 1.081 ms | **1.35 / 1.35** |
| 3 m | `hashmap_siphash` | 2.827 ms (283 ns/query) | 2.865 ms | 1.00 |
| 3 m | `hashmap_fx` | 2.148 ms | 2.193 ms | 1.32 / 1.31 |
| 3 m | `csr` | 2.097 ms (210 ns/query) | 2.143 ms | **1.35 / 1.34** |

Decision (rule: go only at ≥ 1.5× per query with identical results): **no-go.** CSR reaches 1.35× at 0.5 m and 1.34×
at 3 m. Neither radius reaches 1.5×, so the decision does not depend on the radius. The Fx-hasher variant alone reaches
1.27–1.32×, which is most of the CSR gain.

Rebuild cost (median; one tile = 1 000 boxes, full scene = 10 000 boxes):

| Build | 1 000 boxes, run 1 / run 2 | 10 000 boxes, run 1 / run 2 |
| :--- | ---: | ---: |
| `CsrGrid::build` | 53.4 µs / 55.2 µs | 704 µs / 704 µs |
| `ColliderGrid::insert` loop | 197 µs / 227 µs | 1.354 ms / 1.387 ms |

Stability: the medians of all query and CSR build lines differ by at most 2.2 % between the runs. The
`ColliderGrid::insert` loop at 1 000 boxes differs by 15 % and is **unstable**; read its numbers as a range only.

Fairness, and what was done differently:
- Both grids get the same boxes (`SEED`, 10 000 boxes, centres in a 1 km square, half-extents 1–4 m, uniform headings)
  and the same query points (uniform over 1.1 km, so the set includes empty cells and points outside the box domain).
- The `ColliderGrid` takes a key (`u32`, the box index). Its query returns references, so each variant copies into one
  reused `Vec<Obb>` and then does the same sort and dedup. This shared sort and dedup is inside the timed loop for every
  variant. It dilutes the ratio; a lookup-only ratio was not measured.
- The CSR is bounded (fixed 64 × 64 cells) and built once for the whole scene. A per-tile CSR would be smaller; this
  was not measured. Its build time includes one copy of the box array.
- The Fx variant is a copy of `ColliderGrid` with another hasher, so it measures the hasher, not the grid code.

Effect of rebuild cost: a CSR cannot remove one tile's boxes. Driving loads and unloads tiles, so a CSR would be rebuilt
from the remaining boxes on each change. At 10 000 boxes that is about 0.7 ms per rebuild here, against about 1.4 ms for
inserting the same boxes into the HashMap grid. A rebuild is therefore cheaper than the current insert loop, but it is a
full rebuild per event, and the HashMap can add and remove a tile piece by piece. Remove cost on the HashMap grid
(`retain` over all entries) was not measured.

Environment: `uptime` load at the end of run 1 was 1.76 and at the end of run 2 was 1.11. The load at the start of the
runs was not recorded: the script took its timestamp when it queued the lock, not when it got it.

## Clean-room note

Synthetic boxes only. No OMSI asset is read (ADR-0002).

## Decision brief (2026-12-31)

Two open questions.

### Q1. Accept the no-go for the CSR grid?
The measured speed-up is 1.35 at 0.5 m and 1.34 at 3 m; the rule requires at least 1.5 (ticket lines 38, 61-63).
- **a. Accept the no-go; keep the HashMap grid (recommended).** Benefit: no change. Cost: none now. Risk: none in this measurement.
- **b. Change only the hasher to an Fx-style hasher.** Benefit: 1.27 to 1.32 with a small change (ticket lines 57, 60). Cost: a hasher decision. Risk: it is below the 1.5 rule, so it needs a separate decision; the key-collision behaviour of the hasher for real keys is unverified.
- **c. Re-measure with a lookup-only timing first.** Benefit: removes the dilution from the shared sort and dedup (ticket lines 81-82). Cost: a new measurement. Risk: changing the measure after seeing the result looks like moving the goal posts.
- **Evidence:** ticket lines 63-65 and 77-86. Source: `crates/opts-collision/src/grid.rs:10-12` (HashMap of cells).
- **Recommendation:** a. Run c only if the owner wants a second look, and set the rule before measuring.
- **If the owner defers:** the HashMap grid stays. Nothing breaks.
- **Owner needs:** accept the no-go, or choose b or c.

### Q2. Is the remove cost of the HashMap grid a concern for tile unloading?
Not measured (ticket lines 90-91). A CSR must be rebuilt on each change (about 0.7 ms at 10 000 boxes, ticket line 88).
- **a. Measure the remove cost (recommended before any CSR revisit).** Benefit: complete comparison. Cost: bench time.
- **b. Skip it.** Risk: a blind spot in the comparison.
- **Owner needs:** nothing, unless it changes the priority.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Accept the no-go and keep the `HashMap` grid; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Measure the removal cost only if CSR is considered again; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
