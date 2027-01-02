---
id: OPTS-174
type: task
title: "C1: new crate `opts-spatial-lanes` (L2) for lane grids, arc-length tables and CSR collision"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0196
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-174: C1: new crate `opts-spatial-lanes` (L2) for lane grids, arc-length tables and CSR collision

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0196](../../../src/roadmap/phase-20/M-0196.md) (phase 20) |
| **Status** | open: approved 2026-12-11 with the traffic tick work; `crates/opts-spatial-lanes` does not exist (M-0196 not started) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C1 |

## Summary

Replaces the linear scans in `opts-traffic` (`gaps.rs:38`, `obstacles.rs:57-68`, `:88-92`) and the `HashMap` grid in `opts-collision/src/grid.rs:10-12`. Dependency-free; L2, no Bevy.


## Owner decision (2026-12-11)

C1 decided 2026-12-11: create `opts-spatial-lanes`, together with the traffic tick work (M-0185). ADR 0065 approved (Q5); the ADR file is written when the crate is created.
## Decision needed

- ADR 0065 (not yet written; proposed number).
- Obstacle pass at 5k agents, 50 obstacles, below 1 ms per step (estimate, to be set from the baseline).

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss174-2026-12-24.md): the leader scan the issue names has already changed, and the remaining cost is the per-step arc samples and the obstacle-by-lane pass. Measure before creating the crate; ADR 0065 is not written.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Nothing is decided. Same crate-or-module question as OPTS-184; the two briefs should be decided together.

**Premise check (verified).** `crates/opts-spatial-lanes` does not exist. `crates/opts-traffic-lanes` exists and already holds part of the traffic speed-up (M-0185, per OPTS-184). The obstacle scan the ticket names is at `crates/opts-traffic/src/obstacles.rs` (verified by the OPTS-172 brief's grep). The leader scan has already changed (OPTS-174 note, second-hand).

### Question 1. New crate, or module in `opts-traffic-lanes`?

- **(A) Module first** (recommended). Benefit: no new L2 crate, no new ADR until a bench needs one. Cost: a later move if the crate is needed. Risk: low.
- **(B) New crate now**, as the owner decided on 2026-12-11 (ADR 0065 approved). Benefit: matches the decision. Cost: a crate, an ADR, and a review of an unbuilt boundary. Risk: an unnecessary cut.

**Recommendation: (A) until the baseline (OPTS-238) shows the need.** **If the owner defers:** nothing is built; the ADR stays unwritten.

**Owner provides:** confirmation that the crate decision of 2026-12-11 can be re-checked after the bench.

### Question 2. ADR 0065: when is it written?

Approved on 2026-12-11 (OPTS-184). The file does not exist (verified: `docs/decisions/` has no `0065`). **Recommendation:** write it in the milestone that creates the crate or module, with the content the owner has approved. **Owner provides:** nothing now.

### Question 3. Which threshold applies to the obstacle pass?

The ticket proposes below 1 ms per step at 5,000 agents and 50 obstacles, "estimate, to be set from the baseline". The bench `traffic_obstacle_pass` exists (`crates/opts-benchmark/benches/traffic_step.rs:58`, verified), with obstacle counts 0, 50 and 200. **Recommendation:** run the baseline first and let the owner set the threshold from the numbers. **If the owner defers:** no threshold, so no pass or fail.

**Owner provides:** the baseline run and the threshold choice.

**Evidence gaps.** The `gaps.rs:38` pointer in the ticket's summary was not found at `crates/opts-traffic/src/gaps.rs`.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Module in `opts-traffic-lanes` first; a crate only if the bench shows the need; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: ADR 0065 is written in the milestone that creates the crate; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q3.** Decision 2027-01-02: No threshold until the baseline has run; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
