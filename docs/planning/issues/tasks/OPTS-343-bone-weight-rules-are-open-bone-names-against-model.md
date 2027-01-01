---
id: OPTS-343
type: task
title: "Bone-weight rules are open: bone names against model.cfg and weight normalisation (o3d question Q-010)"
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

# OPTS-343: Bone-weight rules are open: bone names against model.cfg and weight normalisation (o3d question Q-010)

## Description

Gap G5 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`o3d.md` Q-010 asks whether bone names match `model.cfg` and how weights are normalised. The bone-weight chunk is described in `o3d.md:188-211` and read by `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:163-174`. Skinned meshes are not authored by the SDK yet.

## Done when

- [ ] Q-010 is answered, or split into named open questions, in `o3d.md`.
- [ ] The SDK rule for skinned meshes is stated: either not authored (with the reason), or the bone-name and normalisation rules.
- [ ] The open part, if any, names the test that settles it.

## Resolution

Open.
