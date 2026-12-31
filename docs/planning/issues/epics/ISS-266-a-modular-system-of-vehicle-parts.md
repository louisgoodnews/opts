---
id: ISS-266
type: epic
title: "Epic: a modular system of vehicle parts"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: ISS-264
blocked_by: []
relates_to: [ISS-272]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-266: Epic: a modular system of vehicle parts

## Description

Adjustable parts for vehicles: body sections, window rows, doors, wheels, axles, lamps, mirrors, seats, handrails, driver's desk. Each part has named dimensions and fixed joints to its neighbours. The agent changes numbers and combines parts; the geometry comes from the part.

One part serves many vehicles, and an improved part improves all of them. This is approach A1 of the [earlier research](../../../dev/research/blender-toolkit/205-novel-approaches.md), extended from one bench to whole vehicles.

## Done when

- [ ] A specification says what a part is: dimensions, joints, materials, moving pieces and limits.
- [ ] A first set is enough for one simple solo bus.
- [ ] Parts that do not fit together are reported with the names of both joints.
