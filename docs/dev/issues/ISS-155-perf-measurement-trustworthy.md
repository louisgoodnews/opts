# ISS-155: Performance measurements are not yet trustworthy: fixed protocol and idle machine first

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0183](../../src/roadmap/phase-20/M-0183.md) (phase 20) |
| **Status** | approved 2026-12-11 by the owner (not started) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §1.1 item 1; §7; §2.3 |

## Summary

The board records that M-0122 frame times cannot separate settings on a loaded machine (`docs/dev/BOARD.md:117`, `:166`). The audit's first recommendation is a fixed protocol and benches before any other item is ranked by measured gain.

## Owner decision (2026-12-11)

R1 approved: measure first on an idle machine. This goes first, before any other change in the phase.

## Acceptance

- Protocol page written; load average below 2 for 60 s before each run; five repetitions; p50, p99, 1 % low.
- New benches of §7.2 (traffic, compose, coordinator) exist; spawn and script benches follow with their milestones. Status: committed on `agent/m0183-benches` in `crates/opts-benchmark/benches/` (`traffic_step.rs`, `ground_compose.rs`, `coordinator.rs`), awaiting the merge step; frame runs not started.
- Every report names load average and lock state.
