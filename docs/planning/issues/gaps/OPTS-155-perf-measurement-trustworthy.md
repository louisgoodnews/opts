---
id: OPTS-155
type: gap
title: "Performance measurements are not yet trustworthy: fixed protocol and idle machine first"
status: done
resolution: completed
priority: critical
severity: null
milestone: M-0183
epic: null
blocked_by: []
relates_to: []
commits: [26229920, b1fefaa0]
labels: []
created: 2026-12-11
updated: 2026-12-25
---

# OPTS-155: Performance measurements are not yet trustworthy: fixed protocol and idle machine first

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0183](../../../src/roadmap/phase-20/M-0183.md) (phase 20) |
| **Status** | done: M-0183 ticked on the board; protocol, idle gate, three benches and frame runs (`26229920`, `b1fefaa0`); spawn and script benches follow with their milestones; gaps in the [research note](../../../dev/research/iss155-2026-12-24.md) |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 1; §7; §2.3 |

## Summary

The board records that M-0122 frame times cannot separate settings on a loaded machine (`docs/planning/BOARD.md:117`, `:166`). The audit's first recommendation is a fixed protocol and benches before any other item is ranked by measured gain.

## Owner decision (2026-12-11)

R1 approved: measure first on an idle machine. This goes first, before any other change in the phase.

## Acceptance

- [x] Protocol page written: `docs/src/architecture/performance-measurement-protocol.md` (merged in `26229920`).
- [x] Idle gate script: `scripts/measure_gate.py` prints the report line (uptime, load, lock states) and exits 3 at 1-minute load 2 or higher; tested by `scripts/test_measure_gate.py` (merged in `26229920`).
- [x] Five frame runs on Spandau and Bad Hügelsdorf at fixed quality, under the load-before-only rule (2026-12-11, all ten exit 0, all pre-run gates valid). Berlin-Spandau average 11.312 to 11.633 ms (spread 0.321 ms, 2.8 %); Bad Hügelsdorf average 8.647 to 8.909 ms (spread 0.262 ms, 3.0 %). Two earlier attempts with an after-run gate were invalid: the game's own load pushed the post-run reading above 2 in every run.
- New benches of §7.2 (traffic, compose, coordinator) exist in `crates/opts-benchmark/benches/` (`traffic_step.rs`, `ground_compose.rs`, `coordinator.rs`), merged with this change; spawn and script benches follow with their milestones.
- Every report names load average and lock state.

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss155-2026-12-24.md): the protocol and the idle gate exist, but the gate reads one load sample instead of the 60 s the protocol asks for, and the five 2026-12-11 runs have no raw output in the repository.
