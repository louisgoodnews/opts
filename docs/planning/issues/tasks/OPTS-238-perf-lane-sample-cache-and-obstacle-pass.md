---
id: OPTS-238
type: task
title: "cache lane sample lists and measure the obstacle pass"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0195
epic: null
blocked_by: []
relates_to: [OPTS-172]
commits: []
labels: []
created: 2026-12-27
updated: 2027-01-02
---

# OPTS-238: cache lane sample lists and measure the obstacle pass

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0195](../../../src/roadmap/phase-20/M-0195.md) (phase 20) |
| **Status** | open: not Ready. The cache is the one go from [OPTS-172](OPTS-172-perf-n8-arc-length-tables.md); the measurement comes first |
| **Area** | performance, traffic obstacles |

## Summary

The research spike for [OPTS-172](OPTS-172-perf-n8-arc-length-tables.md) answered that a closed-form `point_at` needs no arc-length table, and that a 1 m table cannot meet the 1e-9 m criterion on curved lanes. What remains is `add_phantoms` (`crates/opts-traffic-lanes` obstacles, `obstacles.rs:84-133`): `arc_samples(length)` is rebuilt for every lane on every step when an obstacle exists (`obstacles.rs:89-93`, `footprint.rs:16-24`). Per the desk note (`docs/dev/research/iss162-178-sim-data-structures-2026-12-23.md`, section 4.3) that is about 20k, 100k and 200k pushes per step at 1k, 5k and 10k agents.

## Acceptance criteria

- Bench group `traffic_obstacle_pass` in `crates/opts-benchmark/benches/traffic_step.rs`: agents {1k, 5k, 10k} × obstacles {0, 50, 200}, same seed, 1/64 s step. The obstacle pass is the difference between 0 and N obstacles.
- Split the pass into sample build, coarse lane scan and footprint work, and record the split.
- Cache `arc_samples` per lane as a separate variant; outputs identical to the current code.
- Record the memory per lane on the three reference maps (owner runs the loader; see the Owner note below).

## Owner note

The memory-per-lane figure needs the three reference maps on the owner's installation. The agent cannot produce it.

## Clean-room note

Synthetic bench topology only. No OMSI asset is read (ADR-0002).

## Measurement (2026-12-31)

Bench: `traffic_obstacle_pass` (agents {1k, 5k, 10k} x obstacles {0, 50, 200}, seed 183, 1/64 s step) and `traffic_obstacle_parts` (the 200-obstacle pass split into sample build, coarse lane scan and footprint work). The first is in `crates/opts-benchmark/benches/traffic_step.rs`, the second in `obstacle_parts.rs` (split out in a later commit for the 150-line rule; the code is the same). Commit `a87fc95a`. Run with `cargo bench -p opts-benchmark --no-default-features --bench traffic_step -- traffic_obstacle --sample-size 20 --measurement-time 2 --warm-up-time 1`.

Deviation from the default settings (100 samples, 5 s): the grid was run with 20 samples and 2 s measurement time. The grid itself is unchanged. At the default settings the criterion progress lines already projected several minutes for the grid, so the sample count and time were reduced, not the grid.

Split: the three parts are replicas of the private functions in `opts_traffic::obstacles` and `footprint.rs`, written with public types only. Nothing private was made public. The setup asserts that the footprint replica finds the same number of phantoms as `TrafficWorld::phantom_count()`; that assertion held in every run.

Uptime and locks: grid run before the final runs, load 2.63 at 15:30:34, under the build lock. Final runs, both in one hold of `build.lock`: run 1 load 1.51 at 15:55:22 to 16:03:28 (load 1.40); run 2 started right after run 1 and ended at 16:09:43 (load 1.00). The `start` stamp that run 2 writes to its log is wrong (it shows 15:55:22): the outer shell expanded the timestamp early. Other agents' builds were queued on the same lock; the machine was not otherwise idle.

Stability: the medians are not printed by criterion; the table gives criterion's point estimate (mean) in ms. Medians differ by more than 5 % between the two final runs in most cells (for example 1k/0 obstacles 0.33 vs 0.52 ms, 10k/200 obstacles 25.4 vs 17.3 ms), so **these numbers are unstable**. Criterion's own change lines report the same. The conclusions below use only the sample build share, which stays on one side of 10 % in every run.

| Cell (ms, mean) | grid run | final run 1 | final run 2 |
| :--- | ---: | ---: | ---: |
| 1k, 0 obstacles | 0.288 | 0.328 | 0.522 |
| 1k, 200 obstacles | 1.815 | 2.099 | 1.677 |
| 5k, 0 obstacles | 1.859 | 2.830 | 1.752 |
| 5k, 200 obstacles | 6.929 | 7.574 | 6.985 |
| 10k, 0 obstacles | 6.096 | 5.385 | 5.610 |
| 10k, 200 obstacles | 16.039 | 25.415 | 17.325 |

Obstacle pass at 200 obstacles (N = 200 minus N = 0): 1k 1.53 / 1.77 / 1.16 ms; 5k 5.07 / 4.74 / 5.23 ms; 10k 9.94 / 20.03 / 11.72 ms (grid run / run 1 / run 2).

Split at 200 obstacles (ms, mean; grid run / run 1 / run 2):

| Part | 1k | 5k | 10k |
| :--- | ---: | ---: | ---: |
| sample build | 0.061 / 0.062 / 0.064 | 0.399 / 0.308 / 0.306 | 0.640 / 0.631 / 0.640 |
| coarse lane scan | 0.018 / 0.019 / 0.018 | 0.103 / 0.087 / 0.094 | 0.173 / 0.165 / 0.170 |
| footprint work | 1.272 / 1.224 / 1.207 | 4.667 / 5.554 / 4.485 | 9.151 / 8.617 / 8.684 |

Share of sample build in the split (sample / sum of the three parts): 4.5 to 5.0 % at 1k, 5.2 to 7.7 % at 5k, 6.4 to 6.7 % at 10k. Share of the measured obstacle pass: 3 to 8 % at 200 obstacles. Both are below the 10 % threshold in every run.

Decision: the sample build is under 10 % of the obstacle pass, so **no cache is added** (step 4 of the task). The footprint scan, not the sample build, is the cost: about 90 % of the split at 10k agents and 200 obstacles. Caching the samples would not pay for its memory, and no production code changed in this ticket.

Memory per lane, derived from the data structure (not measured on a map). A lane of 100 m gives 101 samples (`s` = 0, 1, ..., 100). As `f64` that is 808 bytes. `Vec` grows by doubling from 4, so the buffer built by `arc_samples` has capacity 128: 1,024 bytes on the heap. Stored per lane as a `(LaneId, Vec<f64>)` pair, the entry adds 32 bytes (4-byte id, 24-byte `Vec` header, padding). That is about 1,056 bytes per 100 m lane, or about 10.6 bytes per metre of lane. The three reference maps: **open**, the owner's installation has to run the loader; the agent cannot produce that figure.

Commits: `test(benchmark)` for the bench and this section. No `perf(traffic)` commit, because step 3 does not apply.

## Decision brief (2026-12-31)

Two open questions. Pointer defect in the ticket: it cites `crates/opts-traffic-lanes/.../obstacles.rs:84-133`. The function is `add_phantoms` at `crates/opts-traffic/src/obstacles.rs:84` (verified), and `arc_samples` is in `crates/opts-traffic/src/obstacles/footprint.rs:16`.

### Q1. Waive the acceptance item "cache `arc_samples` per lane", since the measured sample build is under 10 % of the obstacle pass (ticket lines 78-80)?
- **a. Waive: no cache, close with the measured split (recommended).** Benefit: no memory cost, no code. Cost: the written criterion is not met. Risk: a later need for the cache must be measured again.
- **b. Build the cache as a separate variant anyway.** Benefit: criterion met. Cost: memory per lane, derived at about 10.6 bytes per metre (ticket line 82; not measured on any map). Risk: memory on large maps.
- **c. Re-run the bench with the default settings before deciding.** Benefit: stable numbers. Cost: a long run. Risk: none.
- **Evidence:** ticket lines 47-58 (medians differ by more than 5 % between runs, for example 10k/200 at 25.4 and 17.3 ms), lines 78-80 (share of sample build 4.5 to 7.7 %, below 10 % in every run).
- **Recommendation:** c, then a. The 10 % threshold holds in every run, so a is supported even with the noise.
- **If the owner defers:** the ticket stays in backlog; no code changes.
- **Owner needs:** waive the criterion (a), or order b.

### Q2. Memory per lane on the three reference maps.
- **a. Owner runs the loader and records the figure.** Benefit: a real number. Cost: owner time. Risk: none.
- **b. Accept the derived estimate (recommended).** Benefit: nothing to run. Cost: unverified on real maps. Risk: an underestimate if real lanes differ from the 100 m model.
- **Recommendation:** b. Option a is needed only if Q1 is answered with b.
- **Owner needs:** the loader run only if Q1 = b.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Waive the cache. The ticket stays open until its text is updated; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Accept the derived estimate of memory per lane; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
