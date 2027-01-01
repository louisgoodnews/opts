---
id: OPTS-339
type: task
title: "Frame labels disagree between the o3d, vehicle and animation pages; the scenery-to-mesh frame is not stated"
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

# OPTS-339: Frame labels disagree between the o3d, vehicle and animation pages; the scenery-to-mesh frame is not stated

## Description

Gap G1 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`o3d.md:124-126` says +Y up, +Z forward (left-handed). `model_cfg.md:213` calls the vehicle frame "OMSI axes (x right, y forward, z up)", and `animation-axes.md:6` calls the same OMSI frame left-handed with Y up. The relation between scenery-object space and mesh space is not stated anywhere.

## Done when

- [ ] One page states the mesh, vehicle and scenery-object frames and the mapping between them.
- [ ] The other pages (`o3d.md`, `model_cfg.md`, `animation-axes.md`) link to that statement and use the same labels.
- [ ] `grep -rn "left-handed\|right-handed" docs/src/formats docs/src/architecture` shows no contradicting label.

## Resolution

Open.
