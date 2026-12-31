---
id: ISS-313
type: task
title: "Blocking paths for specific vehicle types"
status: in-progress
resolution: null
priority: high
severity: null
milestone: M-0049
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-313: Blocking paths for specific vehicle types
## Description

Blocking paths for specific vehicle types (M-0049, code and spec). Checked on 2026-10-19: the map tile holds `[rule]` records for `trucks`, `bus` and `no_cars` (counts 225, 89 and 82 in 500 sampled tiles) on a `[path]`. `LaneRules::allows(class)` already applies them to AI lane choice, spawning and lane changes.

Open: whether a rule stops the player (not found in OMSI's behaviour), a `taxi` type, and the meaning of the values and flags per type (the tiles page, marked as an open question).

## Done when

- [ ] It is decided, and tested, whether a rule stops the player.
- [ ] The `taxi` type is added, or the card's question is answered and recorded.
- [ ] The meaning of the values and flags per type is recorded on the tiles page.
