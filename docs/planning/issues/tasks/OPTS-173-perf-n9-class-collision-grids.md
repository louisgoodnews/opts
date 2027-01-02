---
id: OPTS-173
type: task
title: "N9: static CSR collision grid and per-class traffic grids"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0196
epic: null
blocked_by: []
relates_to: [OPTS-239]
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-173: N9: static CSR collision grid and per-class traffic grids

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0196](../../../src/roadmap/phase-20/M-0196.md) (phase 20) |
| **Status** | open: spike answered on desk 2026-12-27: traffic half no-go (no consumer); static CSR waits for the 1.5× bench in [OPTS-239](OPTS-239-perf-collision-grid-csr-bench.md). See "Spike answers, 2026-12-27" in the desk note |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N9 |

## Summary

Static scenery in a read-only CSR grid built once per tile; traffic in a grid rebuilt per step with a generation counter. Current layout: `HashMap` of `Vec` per cell (`crates/opts-collision/src/grid.rs:10-12`).


## Owner decision (2026-12-11)

N9 decided 2026-12-11: research spike first (CSR grid against the current `HashMap` grid).
## Falsification

- Falsified if the CSR grid is not at least 1.5× faster per query at 10k static boxes.
- Rebuild cost per tile load recorded.

## Research (2026-12-23)

Desk research note: [iss162-178-sim-data-structures-2026-12-23](../../../dev/research/iss162-178-sim-data-structures-2026-12-23.md).

- Answered: current layout is `HashMap<(i32,i32), Vec<(K, Obb)>>` with 16 m cells; `remove` is O(all entries) (section 5.1).
- Only static, tile-keyed users exist. No traffic box grid exists in the repo, so the per-class traffic grid has no consumer (section 5.1).
- CSR design sketched; literature found as snippets only (section 5.2).
- Open for measurement: CSR query speed-up at 10k boxes (criterion 1.5×) and rebuild cost. Bench proposed: `collision_grid.rs` (section 5.4).

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Nothing is decided. A bench file already exists, which the ticket did not have when it was written.

**Premise check (verified).** The current layout is a `HashMap` of `Vec` per cell (`crates/opts-collision/src/grid.rs:10-12`, verified). The state note reports 16 m cells and an O(all entries) `remove` (second-hand). No traffic box grid exists, so the per-class traffic grid has no consumer (state note §5.1).

The bench exists: `crates/opts-benchmark/benches/collision_grid.rs` compares the `HashMap` grid with a bench-local CSR grid and times the build (verified by its header). The OPTS-239 ticket (status open, not ready) still needs the result on an idle machine.

### Question 1. Build the static CSR grid now, run the 1.5× bench first, or close?

- **(A) Run the bench first** (recommended). Benefit: the 1.5× criterion decides with a number. Cost: an idle machine window. Risk: none.
- **(B) Build the CSR grid now.** Benefit: a faster query if the gain is real. Cost: a second grid in the product. Risk: the gain is below 1.5× and the grid is wasted.
- **(C) Close N9 as no-go.** Reasonable if the bench shows less than 1.5× at 10k boxes.

**Recommendation: (A).** **If the owner defers:** the `HashMap` grid stays; no harm.

**Owner provides:** the bench run on an idle machine (OPTS-239).

### Question 2. Drop the per-class traffic grid?

No consumer exists (verified by the note's search). **Recommendation: drop it from N9 and keep only the static question.** **Owner provides:** confirmation.

**Evidence gaps.** The 16 m cell size and the `remove` cost are second-hand.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The bench has run; no CSR grid; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Drop the per-class traffic grid from N9; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
