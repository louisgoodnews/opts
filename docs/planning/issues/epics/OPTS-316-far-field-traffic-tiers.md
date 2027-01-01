---
id: OPTS-316
type: epic
title: "Epic: far-field traffic tiers with exact lane-queue handoff"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: ["OPTS-318"]
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-316: Epic: far-field traffic tiers with exact lane-queue handoff
## Description

Lower the per-step traffic cost at 5k to 10k agents by integrating agents the player cannot see at a coarse rate, with exact handoff to full mode on approach (report R3; builds on OPTS-156 and N2). Needs an owner decision on fidelity first.

Research report: [runtime-proposals-2026-12-31.md](../../../dev/research/runtime-proposals-2026-12-31.md).

## Planned child tasks (not yet filed)

- Owner decision on far-agent fidelity.
- Measure: share of agents beyond 500 m in a recorded session; step time at 1k, 5k, 10k.
- Prototype the exact handoff (lane position and queue order).
- Re-record the determinism baseline.
