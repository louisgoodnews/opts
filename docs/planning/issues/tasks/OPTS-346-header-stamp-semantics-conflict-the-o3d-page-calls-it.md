---
id: OPTS-346
type: task
title: "Header stamp semantics conflict: the o3d page calls it opaque and ignored, but the parser treats a non-default stamp as a key"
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

# OPTS-346: Header stamp semantics conflict: the o3d page calls it opaque and ignored, but the parser treats a non-default stamp as a key

## Description

Gap G8 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`o3d.md:90-101` calls the stamp "opaque, ignored". `crates/opts-omsi-binary/src/formats/o3d/parse.rs:161` treats any stamp other than `0xFFFFFFFF` as an encryption key. The editor treats keyed meshes as read-only (`docs/src/editor/README.md:84`).

## Done when

- [ ] The o3d page describes the stamp the way the parser uses it, with the plain marker `0xFFFFFFFF`.
- [ ] The comment at `parse.rs:161` and the page say the same thing.
- [ ] The editor read-only rule (`docs/src/editor/README.md:84`) is linked from the stamp description.

## Resolution

Open.
