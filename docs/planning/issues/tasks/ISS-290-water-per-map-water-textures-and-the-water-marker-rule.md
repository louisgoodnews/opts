---
id: ISS-290
type: task
title: "Water: per-map water textures and the [water] marker rule"
status: in-progress
resolution: null
priority: critical
severity: null
milestone: M-0067
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-290: Water: per-map water textures and the [water] marker rule
## Description

Water: format semantics, parser and rendering (M-0067, R-02) is in progress. Water is drawn since 2026-10-16, and the depth tint is done (2026-10-18). Tests verified passing on `master` on 2026-12-31.

Open:

- the per-map water textures (47 maps by fixed name, Q-M08);
- the `[water]` marker rule and in-tile interpolation (Q-M07), which need an in-engine OMSI check.

## Done when

- [ ] The per-map water textures are decided and applied for the 47 maps (Q-M08).
- [ ] The `[water]` marker rule is decided (Q-M07) and checked in the engine against OMSI.
- [ ] In-tile interpolation is checked in the engine against OMSI.
