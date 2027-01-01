---
id: OPTS-342
type: task
title: "Matrix chunk export is undefined: the docs say OPTS applies only scale and translation but do not say what an exporter writes"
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

# OPTS-342: Matrix chunk export is undefined: the docs say OPTS applies only scale and translation but do not say what an exporter writes

## Description

Gap G4 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`o3d.md:186` says OPTS applies only scale and translation, and about 60,000 corpus files carry axis permutations (`o3d.md:175-186`). No doc says whether an exporter writes a matrix chunk, so the default is undefined.

## Done when

- [ ] The o3d page states what an exporter writes for the matrix chunk (none, or an explicit matrix) and why.
- [ ] The export rule names the reader behaviour it relies on (`crates/opts-omsi-binary/src/formats/o3d/chunks.rs`).
- [ ] The rule is checked by a test that round-trips an exported mesh.

## Resolution

Open.
