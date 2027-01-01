---
id: OPTS-341
type: task
title: "Box conventions conflict: scenery boxes are half-extents, vehicle boxes are full extents, and one register path doubles the scenery value"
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

# OPTS-341: Box conventions conflict: scenery boxes are half-extents, vehicle boxes are full extents, and one register path doubles the scenery value

## Description

Gap G3 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`sco.md:213` says the scenery `[boundingbox]` is half-extents with "same layout as in `.bus`". `bus.md:325-332` says full extents. `crates/opts-world-load/src/traffic/graph/register.rs:62-63` doubles the scenery value. `content-assets.md` section 4 says scenery boxes "mix" conventions, which no cited count supports.

## Done when

- [ ] Each format states one box convention, and the two pages do not say "same layout" for different meanings.
- [ ] The claim that scenery boxes "mix" conventions is either backed by a cited count or removed.
- [ ] `register.rs:62-63` matches the documented scenery convention, or a linked fix ticket records the mismatch.

## Resolution

Open.
