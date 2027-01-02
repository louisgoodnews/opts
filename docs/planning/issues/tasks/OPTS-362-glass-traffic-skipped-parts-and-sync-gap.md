---
id: OPTS-362
type: task
title: "Glass on traffic: skipped glass parts and the look sync gap"
status: backlog
resolution: null
priority: low
severity: minor
milestone: M-0176
epic: null
blocked_by: []
relates_to: [OPTS-141]
commits: []
labels: []
created: 2027-01-02
updated: 2027-01-02
---

# OPTS-362: Glass on traffic: skipped glass parts and the look sync gap

## Description

Follow-up of the traffic glass check ([OPTS-141](OPTS-141-glass-visual-traffic.md), decision 0099, Q1). Two points stay open:

- 38 of 105 glass decisions in one probe run got no glass copy, because the part is edited at run time. OPTS-141 records that on traffic vehicles the skipped parts are light-map parts (`AI_Light`); whether any of them is a window that looks wrong with AO on is not measured. The probe predates the present gate, which no longer excludes light-mapped parts (`glass_copy.rs`, `is_runtime_edited`), so the count has to be taken again.
- `vehicle_alpha_scale_system` (`crates/opts-bevy/src/vehicle_lights/alpha.rs`) clones a window's standard material on first change. `sync_glass` (`crates/opts-bevy/src/glass/sync.rs`) writes the look to the registered id only, so the clone does not follow a later change of `graphics.glass_reflections`.

## Done when

- [ ] The skipped glass parts on traffic vehicles are counted on the present build and any visible fault is recorded.
- [ ] A test shows that a window with a private alpha copy follows the glass look setting, or the gap is a documented rule.
