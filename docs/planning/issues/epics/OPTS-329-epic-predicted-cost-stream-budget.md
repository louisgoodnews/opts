---
id: OPTS-329
type: epic
title: "Epic: stream budget spends predicted milliseconds with an AIMD correction (P4)"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: [OPTS-326]
relates_to: [OPTS-157, OPTS-165, OPTS-161]
commits: []
labels: [research, performance, streaming]
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-329: Epic: stream budget spends predicted milliseconds with an AIMD correction (P4)
## Description

The frame budget charges an entity count (cap 500) and a wall-clock limit of 8 ms (`crates/opts-stream-budget/src/frame.rs`). Proposal P4 in [cross-runtime-proposals-2026-12-31.md](../../../dev/research/cross-runtime-proposals-2026-12-31.md): an EWMA of measured ms per step class and map, and a budget that shrinks additively on overrun and grows with headroom. This epic starts only after the replay baseline of OPTS-326 exists. No ledger code before that (perf-backlog §3).

## Planned child tasks (not yet filed)

- Measure the ms per step class on the Spandau flight (baseline, no code change).
- Predictor with tests for step classes, and AIMD controller with a hard wall-clock ceiling.
- Compare worst frame, p99, frames above 50 ms and time-to-last-tile against the entity-cap baseline.

## Done when

- [ ] Baseline numbers exist from the replay of OPTS-326, five repetitions.
- [ ] The controller is compared on the same replays, with the time-to-last-tile metric of the owner's 30 % rule.
- [ ] The result is recorded, including the case where it does not win.
