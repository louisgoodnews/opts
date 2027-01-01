---
id: OPTS-315
type: epic
title: "Epic: offline portal and cell visibility for map tiles"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: ["OPTS-318"]
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-315: Epic: offline portal and cell visibility for map tiles
## Description

Cut submitted entities in dense streets with a conservative per-road-cell tile visibility set, stored as a derived product in the content-addressed store (report R2; distinct from GPU occlusion, Q-LC-05).

Research report: [runtime-proposals-2026-12-31.md](../../../dev/research/runtime-proposals-2026-12-31.md).

## Planned child tasks (not yet filed)

- Feasibility bench on one map: entities submitted with and without the visibility set, same pose sequence.
- ADR for the visibility product and its generator version.
- Conservative check: no visible tile omitted on the reference poses.
- Store size and cold/warm load on the three reference maps.
