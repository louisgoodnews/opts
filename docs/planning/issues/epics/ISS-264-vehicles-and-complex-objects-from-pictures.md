---
id: ISS-264
type: epic
title: "Epic: vehicles and complex objects from pictures"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: null
blocked_by: []
relates_to: [ISS-270, ISS-271, ISS-272]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-264: Epic: vehicles and complex objects from pictures

## Description

An AI agent rebuilds a real vehicle for OPTS from pictures and published facts, so that people who do not want to model everything in Blender by hand can create content too. The agent does not draw a free mesh. It assembles the vehicle from a **modular system** of adjustable parts and corrects it until it matches the pictures.

This epic holds the whole plan of [M-0210](../../../src/roadmap/phase-21/M-0210.md). It builds on the [Blender agent toolkit](ISS-200-blender-agent-toolkit-epic.md). Nothing is implemented yet; the owner asked on 2026-12-31 to plan it first.

Children: ISS-265 to ISS-269 (epics), ISS-270 to ISS-272 (research and strategy).

## Done when

- [ ] The strategy (ISS-272) is accepted.
- [ ] The five epics have implementation issues or are dropped with a reason.
- [ ] One bus that OPTS made itself, rebuilt by an agent, drives in the game.
