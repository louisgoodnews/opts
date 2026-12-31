---
id: ISS-238
type: task
title: "cache lane sample lists and measure the obstacle pass"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0195
epic: null
blocked_by: []
relates_to: [ISS-172]
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# ISS-238: cache lane sample lists and measure the obstacle pass

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0195](../../../src/roadmap/phase-20/M-0195.md) (phase 20) |
| **Status** | open: not Ready. The cache is the one go from [ISS-172](ISS-172-perf-n8-arc-length-tables.md); the measurement comes first |
| **Area** | performance, traffic obstacles |

## Summary

The research spike for [ISS-172](ISS-172-perf-n8-arc-length-tables.md) answered that a closed-form `point_at` needs no arc-length table, and that a 1 m table cannot meet the 1e-9 m criterion on curved lanes. What remains is `add_phantoms` (`crates/opts-traffic-lanes` obstacles, `obstacles.rs:84-133`): `arc_samples(length)` is rebuilt for every lane on every step when an obstacle exists (`obstacles.rs:89-93`, `footprint.rs:16-24`). Per the desk note (`docs/dev/research/iss162-178-sim-data-structures-2026-12-23.md`, section 4.3) that is about 20k, 100k and 200k pushes per step at 1k, 5k and 10k agents.

## Acceptance criteria

- Bench group `traffic_obstacle_pass` in `crates/opts-benchmark/benches/traffic_step.rs`: agents {1k, 5k, 10k} × obstacles {0, 50, 200}, same seed, 1/64 s step. The obstacle pass is the difference between 0 and N obstacles.
- Split the pass into sample build, coarse lane scan and footprint work, and record the split.
- Cache `arc_samples` per lane as a separate variant; outputs identical to the current code.
- Record the memory per lane on the three reference maps (owner runs the loader; see the Owner note below).

## Owner note

The memory-per-lane figure needs the three reference maps on the owner's installation. The agent cannot produce it.

## Clean-room note

Synthetic bench topology only. No OMSI asset is read (ADR-0002).
