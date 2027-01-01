---
id: OPTS-353
type: task
title: "No export rule for mesh paths that resolve under neither folder (1.2 % of corpus references)"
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

# OPTS-353: No export rule for mesh paths that resolve under neither folder (1.2 % of corpus references)

## Description

Gap G15 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`model_cfg.md:104` says 98.8 % of `[mesh]` paths resolve from the config folder or `model\`, and 1.2 % resolve under neither. No rule tells an exporter what to write for those paths.

## Done when

- [ ] The model_cfg page states the rule an exporter follows for every `[mesh]` path, including the 1.2 % case.
- [ ] The exporter or validator rejects a `[mesh]` path that resolves under neither folder, with a test.
- [ ] The corpus counts are either cited with their source or marked as quoted.

## Resolution

Open.
