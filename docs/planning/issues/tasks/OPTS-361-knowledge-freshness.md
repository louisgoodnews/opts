---
id: OPTS-361
type: task
title: "Compare and date the stale knowledge hub entries"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-108]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-361: Compare and date the stale knowledge hub entries

## Description

`python3 scripts/knowledge_check.py` reports `fresh` findings (256 on 2027-01-02) and 4 `anchor` findings.
Compare the entries with their spec and code and set the `Verified` date; start with the 16 `omsi-files`
entries. Mark the 7 upstream Bevy entries as external and exempt them
([decision 0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md), OPTS-108 Q3).

## Done when

- [ ] The 16 `omsi-files` entries are compared and dated
- [ ] The upstream entries are marked and exempt, with a test
- [ ] The `anchor` findings are fixed or exempt
