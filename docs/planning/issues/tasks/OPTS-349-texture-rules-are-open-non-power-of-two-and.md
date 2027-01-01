---
id: OPTS-349
type: task
title: "Texture rules are open: non-power-of-two and mip chains, sRGB or linear, and the UV origin against the image origin"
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

# OPTS-349: Texture rules are open: non-power-of-two and mip chains, sRGB or linear, and the UV origin against the image origin

## Description

Gap G11 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`textures.md:195-198` lists Q-TX04 (non-power-of-two sizes and mip chains), Q-TX05 (sRGB or linear) and Q-TX07 (UV against image origin, rated High, tested only for `.bmp`). The SDK recommendation is to export `.dds` and keep power-of-two sizes until Q-TX04 is settled (R-202 summary, item 4).

## Done when

- [ ] Q-TX04, Q-TX05 and Q-TX07 are each answered with the test that settles them, or stay open with an owner and a test plan.
- [ ] The Q-TX07 result covers `.dds` as well as `.bmp`.
- [ ] The export recommendation in the texture docs matches the answer.

## Resolution

Open.
