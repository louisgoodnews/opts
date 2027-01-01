---
id: OPTS-348
type: task
title: "The .sco page says unknown keywords produce a warning, but the parser code does not emit one"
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

# OPTS-348: The .sco page says unknown keywords produce a warning, but the parser code does not emit one

## Description

Gap G10 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`sco.md:561` says unknown keywords produce a `WARN`. `crates/opts-omsi-scenery/src/formats/scenery/sco/parse.rs:47-50` discards the handled flag, and `object/properties.rs:91` returns `Ok(false)`. No warning is emitted in the parser code read for R-202.

## Done when

- [ ] Either the parser emits a warning for an unknown keyword, with a test, or `sco.md:561` is corrected to the actual behaviour.
- [ ] The behaviour is checked against OMSI only if it is recorded as open in the page (OMSI behaviour is not verified here).

## Resolution

Open.
