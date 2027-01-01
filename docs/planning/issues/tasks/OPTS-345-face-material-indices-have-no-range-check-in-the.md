---
id: OPTS-345
type: task
title: "Face material indices have no range check in the reader or in the formats docs"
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

# OPTS-345: Face material indices have no range check in the reader or in the formats docs

## Description

Gap G7 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

Face material indices are stored without a check against the material count (`crates/opts-omsi-binary/src/formats/o3d/parse.rs:125`). No rule in the formats docs covers this.

## Done when

- [ ] A rule in the o3d page and in the validator says a face material index must be below the material count.
- [ ] A fixture with an out-of-range material index is rejected by the validator, with a test that asserts the message.
- [ ] The reader behaviour for this case is stated (rejected, clamped or passed through).

## Resolution

Open.
