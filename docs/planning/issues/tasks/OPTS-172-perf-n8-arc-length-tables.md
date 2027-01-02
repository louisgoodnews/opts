---
id: OPTS-172
type: task
title: "N8: arc-length lookup tables for lane geometry (research)"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0195
epic: null
blocked_by: []
relates_to: [OPTS-238]
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-172: N8: arc-length lookup tables for lane geometry (research)

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0195](../../../src/roadmap/phase-20/M-0195.md) (phase 20) |
| **Status** | open: spike answered on desk 2026-12-27: no-go for the cumulative table; small go to cache lane samples, measured in [OPTS-238](OPTS-238-perf-lane-sample-cache-and-obstacle-pass.md). See "Spike answers, 2026-12-27" in the desk note |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N8 |

## Summary

Each lane polyline gets a cumulative arc-length table and a 1 m sample table, so `point_at(s)` is one lookup and one interpolation. Used in `blocked_by_obstacle` and `add_phantoms` (`obstacles.rs:57-68`, `:88-112`). Estimate 5× to 20× on that pass (not measured).


## Owner decision (2026-12-11)

N8 decided 2026-12-11: research spike first, measured against the lane index of C1 (M-0196).
## Falsification

- Outputs agree to 1e-9 m; falsified if speed-up is below 3×.
- Memory per lane measured on the three maps.

## Research (2026-12-23)

Desk research note: [iss162-178-sim-data-structures-2026-12-23](../../../dev/research/iss162-178-sim-data-structures-2026-12-23.md).

- Answered: `point_at` is closed form on one line or arc; `s` is already arc length; no cumulative table exists (section 4.1).
- Stale premises: `blocked_by_obstacle` is spawn-only (`spawn.rs:26`); `gaps.rs:38` is a binary search now (section 4.2).
- Accuracy: a 1 m table on arcs has chord error about h²/(8R), so the 1e-9 m criterion cannot hold. Proposed no-go for the table; go (small) to cache per-lane sample lists (section 4.4, 4.5).
- Open for measurement: obstacle-pass split (sample build vs O(obstacles × lanes) scan); bench `traffic_obstacle_pass` in `traffic_step.rs`.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The spike is answered; two points remain.

**Premise check.** `point_at` is closed form on a line or an arc, and `s` is already arc length; no cumulative table exists (state note, 2026-12-23 note §4.1; second-hand). `blocked_by_obstacle` is defined at `crates/opts-traffic/src/obstacles.rs:56` and `add_phantoms` at `:84` (both verified). The ticket's claim that it runs at spawn only (`spawn.rs:26`) is not verified by me. The ticket's `gaps.rs:38` path is not found at `crates/opts-traffic/src/gaps.rs`; the gap search may have moved.

**Accuracy argument.** A 1 m sample table on an arc has a chord error of about h²/(8R). For a 50 m radius that is about 2.5 mm, so the ticket's 1e-9 m agreement cannot hold for a table (this arithmetic is mine, not from a bench).

### Question 1. Build the cumulative table, cache the lane samples, or both?

- **(A) No table** (recommended for the table). Benefit: no new accuracy loss. Cost: none. Risk: the ticket's 5× to 20× estimate is not reached on that route.
- **(B) Cache per-lane sample lists** (the state note's small go). Benefit: removes the per-step sample build. Cost: memory per lane (to be measured on the three maps). Risk: small.
- **(C) Both.** Not recommended until (B) is measured.

**Recommendation: (B), gated on OPTS-238 (the obstacle-pass split).** **If the owner defers:** the obstacle pass runs as now.

**Owner provides:** the OPTS-238 bench run on an idle machine.

### Question 2. Change the 1e-9 m criterion?

The falsifier is "outputs agree to 1e-9 m; falsified if speed-up is below 3×". With a table the criterion cannot hold. **Options:** (A) keep 1e-9 m and accept no table (then only the cache is possible); (B) set the tolerance to the measured table error bound and say so in the ticket. **Recommendation: (B) only if the table is ever built; otherwise (A) and record that the criterion applies to the cache, which returns exact values.** **Owner provides:** the tolerance decision.

**Evidence gaps.** The 2.5 mm figure is my estimate for R = 50 m and h = 1 m.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Build neither the table nor the cache now; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Keep 1e-9 m; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
