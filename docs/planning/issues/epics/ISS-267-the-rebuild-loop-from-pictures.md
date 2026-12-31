---
id: ISS-267
type: epic
title: "Epic: the rebuild loop from pictures"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: ISS-264
blocked_by: []
relates_to: [ISS-265, ISS-266]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-267: Epic: the rebuild loop from pictures

## Description

The agent estimates the camera of a picture, renders its own vehicle from the same place, compares both and corrects the numbers: first the outline, then windows and doors, then details. Every round is recorded, so a person can follow and take over.

Similarity of pixels alone is not reliable ([research 205](../../../dev/research/blender-toolkit/205-novel-approaches.md), approach A4). Measured points such as window corners and wheel centres therefore count first.

## Done when

- [ ] The loop improves a deliberately wrong start until measured points are within an agreed distance.
- [ ] It stops by itself when it no longer improves, and says what does not match.
- [ ] A person can change a number by hand, and the agent keeps it.
