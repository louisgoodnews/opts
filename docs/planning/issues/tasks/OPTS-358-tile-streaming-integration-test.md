---
id: OPTS-358
type: task
title: "Integration test of tile streaming over a virtual trajectory"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-070]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-358: Integration test of tile streaming over a virtual trajectory

## Description

`crates/opts-bevy/tests/map_stream_sync.rs` tests the parse coordinator only. Add a test that moves the camera
over tile borders and checks loading and eviction through the streamer in `opts-world-load`
([decision 0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md), OPTS-070 Q3).

## Done when

- [ ] The test drives the streamer over at least two tile borders and asserts which tiles are resident
- [ ] The M-0024 card names it
