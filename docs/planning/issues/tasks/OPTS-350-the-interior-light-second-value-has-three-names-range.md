---
id: OPTS-350
type: task
title: "The interior-light second value has three names: range in the code, range in one doc line, and factor in two others"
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

# OPTS-350: The interior-light second value has three names: range in the code, range in one doc line, and factor in two others

## Description

Gap G12 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`crates/opts-omsi-vehicles/src/formats/vehicles/model/ast/light.rs:11` calls it `range`. `model_cfg.md:127` says range. `model_cfg.md:227` and `:377` call it a factor. Line 377 is an unfinished "needs verification" note.

## Done when

- [ ] One name for the second value is used in `model_cfg.md` and in `light.rs`, with the reason.
- [ ] The unfinished note at `model_cfg.md:377` is resolved or removed.
- [ ] The exporter rule for `[interiorlight]` (8 lines) names the meaning of that value.

## Resolution

Open.
