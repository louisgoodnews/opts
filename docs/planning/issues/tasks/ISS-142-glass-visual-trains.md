---
id: ISS-142
type: task
title: "Visual check: train windows from a platform, with and without AO"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0176
epic: null
blocked_by: []
relates_to: []
commits: [efe570e2]
labels: []
created: 2026-12-05
updated: 2026-12-25
---

# ISS-142: Visual check: train windows from a platform, with and without AO

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | in progress: supporting glass light-map code committed (`efe570e2`); the train-window capture and the owner's look are not done |

## Problem

The glass copies on trains (ISS-139) have no visual check. A train window seen from a platform, with AO on and off.

## Story 2.1: the view

- [ ] Find a train on a track near a platform (`traffic.dump` lists the rail agents, if they are in it, otherwise the rail AI pool). Verified by: a screenshot with a train window in view.
- [ ] Compare AO on and off, the window crop. Verified by: the numbers in the issue.

## Story 2.2: sign-off

- [ ] The owner's look before closing. Verified by: the owner's answer.

## Done when

- All stories above are checked, the owner has looked, and the gates pass.

## Research (2026-12-24)

Desk note: [../research/iss142-2026-12-24.md](../../../dev/research/iss142-2026-12-24.md). Covers the train store path and the shared vehicle rule. No train capture was possible from desk research, so the view and the crop stay open.
