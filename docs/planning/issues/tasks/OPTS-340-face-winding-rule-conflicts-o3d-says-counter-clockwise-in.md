---
id: OPTS-340
type: task
title: "Face winding rule conflicts: o3d says counter-clockwise in mesh space, content-assets says winding is reversed on import"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: OPTS-200
blocked_by: []
relates_to: [OPTS-202]
commits: []
labels: [docs, research]
created: 2027-01-01
updated: 2027-01-01
---

# OPTS-340: Face winding rule conflicts: o3d says counter-clockwise in mesh space, content-assets says winding is reversed on import

## Description

Gap G2 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`o3d.md:147` says faces are counter-clockwise in mesh space. `content-assets.md:17` says winding is reversed on import. No single export rule with a test exists.

## Done when

- [ ] One export winding rule is written once, with the transform from Blender winding to mesh winding.
- [ ] `content-assets.md` and `o3d.md` agree with that rule.
- [ ] A test reads an exported triangle and asserts its winding (or an OMSI check is recorded as the open verification, see G1).

## Resolution

Open.
