---
id: OPTS-314
type: epic
title: "Epic: route-aware tile streaming priority (time to arrival)"
status: blocked
resolution: null
priority: high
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

# OPTS-314: Epic: route-aware tile streaming priority (time to arrival)
## Description

Reduce stalls while driving by ordering tile parses by time to arrival along the route, not by distance (report R1; builds on OPTS-160 and OPTS-157).

Research report: [runtime-proposals-2026-12-31.md](../../../dev/research/runtime-proposals-2026-12-31.md).

## Planned child tasks (not yet filed)

- Measure: frames where a needed tile is not ready, on a fixed Spandau drive (stream trace).
- Prototype: time-to-arrival priority for the coordinator queue, deterministic order kept.
- Check: stall count and time to the last tile, five repetitions.
