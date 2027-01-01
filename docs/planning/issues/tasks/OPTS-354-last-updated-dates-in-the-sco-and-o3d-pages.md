---
id: OPTS-354
type: task
title: "Last-updated dates in the sco and o3d pages are older than the addenda they cite"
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

# OPTS-354: Last-updated dates in the sco and o3d pages are older than the addenda they cite

## Description

Gap G16 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`sco.md` says "Last Updated 2026-10-07" while it cites 2026-11-29 and 2026-11-16 counts. `o3d.md` says 2026-10-05 while it cites 2026-10-18 addenda. The dates do not match the content.

## Done when

- [ ] The "Last Updated" line in `sco.md` and `o3d.md` is the date of the latest cited count or addendum.
- [ ] `grep -n "Last Updated" docs/src/formats/text/sco.md docs/src/formats/binary/o3d.md` shows the corrected dates.
- [ ] The link check passes.

## Resolution

Open.
