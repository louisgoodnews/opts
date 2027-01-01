---
id: OPTS-156
type: task
title: "Traffic tick: linear leader lookup, double `agents_by_lane` rebuild and lane scans for obstacles"
status: done
resolution: completed
priority: critical
severity: null
milestone: M-0185
epic: null
blocked_by: []
relates_to: []
commits: [5cddc00a, 6fd93131, c24257e6, f3fbb22c, 816c4779]
labels: []
created: 2026-12-11
updated: 2026-12-25
---

# OPTS-156: Traffic tick: linear leader lookup, double `agents_by_lane` rebuild and lane scans for obstacles

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0185](../../../src/roadmap/phase-20/M-0185.md) (phase 20) |
| **Status** | done: closed 2026-12-13 with M-0185 at `5cddc00a` (slices `6fd93131`, `c24257e6`, `f3fbb22c`, `816c4779`); about 9x lower p50 in the steady-state bench |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 2; §3.3 |

## Summary

`gaps.rs:38` linear `position` over the lane list; `step.rs:19`, `:24` `agents_by_lane` rebuilt twice per step; `obstacles.rs:88-92` every lane scanned per obstacle with a fresh `Vec`; `obstacles.rs:57-68` 1 m walks per agent.

## Owner decision (2026-12-11)

R2 approved: go ahead with the traffic tick work: lane index, ADR 0065 (approved, Q5), pooled buffers. N2 (snapshot-then-commit) waits for the determinism rules of M-0184.

## Acceptance

- Traffic bench at 1k, 5k, 10k agents, 50 obstacles, fixed seed, five repetitions.
- Final-state hash unchanged for the same seed, or each difference accepted.
- No file over 150 code lines; allow-lists updated.
