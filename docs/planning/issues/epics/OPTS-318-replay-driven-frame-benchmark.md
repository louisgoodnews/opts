---
id: OPTS-318
type: epic
title: "Epic: replay-driven frame benchmark from the scripted drive"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-318: Epic: replay-driven frame benchmark from the scripted drive
## Description

Measurement base for the runtime proposals: record the scripted drive's inputs against fixed ticks, replay headless, and show that the p50 and p99 spread of replays is smaller than that of live drives (report R5).

Research report: [runtime-proposals-2026-12-31.md](../../../dev/research/runtime-proposals-2026-12-31.md).

## Planned child tasks (not yet filed)

- Record a scripted-drive input tape against fixed tick numbers (`opts-scripted-drive`).
- Headless replay with the OPTS-188 seeded determinism baseline.
- Measure p50 and p99 spread: five replays against five live drives, idle machine.
- Decide the tape format with ADR 0071.
