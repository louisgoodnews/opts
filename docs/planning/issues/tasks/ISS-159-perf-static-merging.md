---
id: ISS-159
type: task
title: "Static merging (instancing layer c) is researched but not productised"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0189
epic: null
blocked_by: []
relates_to: [ISS-183]
commits: [87bf1ea6]
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-159: Static merging (instancing layer c) is researched but not productised

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0189](../../../src/roadmap/phase-20/M-0189.md) (phase 20) |
| **Status** | open: the setting `graphics.static_merging` is in (ISS-183, `87bf1ea6`); bench and game check open |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 5; §3.1 |

## Summary

Measured in the research: 16 to 18 % less process CPU per frame in two of three scenes (`docs/src/architecture/instancing-research.md:16`); the research proposes the milestone at `:138`. Gating code: `crates/opts-bevy-instancing/src/lib.rs` (`OPTS_INSTANCING`).

## Owner decision (2026-12-11)

R5 approved: go ahead with static merging, behind a user setting (Q4).

## Acceptance

- Instancing bench on an idle machine, five repetitions, three scenes.
- Setting and default as decided in Q4 (ISS-183).
- Culling granularity and memory risks recorded in the setting's docs.
