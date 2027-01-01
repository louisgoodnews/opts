---
id: OPTS-308
type: story
title: "Camera does not follow the steering"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-308: Camera does not follow the steering
## Description

Found on 2026-12-09 by the owner. The view should pan left or right with the steering input.

## Done when

- [ ] The view pans left with a steering input to the left.
- [ ] The view pans right with a steering input to the right.

## Decision brief (2026-12-31)

No open question found in the ticket body. The two checkboxes describe the wanted pan direction only.

Gaps the owner may want to settle (not questions the ticket asks):

1. **Milestone.** `milestone: null` and `epic: null`. Owner decides which plan holds it.
2. **Which input drives the pan.** The ticket says "steering input" without saying whether it is the steering axis value or the wheel angle. Options: (a) the steering axis value (benefit: works with keyboard and pad; cost: pan speed must be tuned); (b) the wheel angle only (benefit: matches a real wheel; cost: no effect without a wheel). Recommendation: (a).
3. **Pan limit and return.** Not stated. Recommendation: owner sets a maximum pan angle before the work starts.

Evidence read: grep for `steer` under `crates/opts-bevy/src/camera` finds it only in `crates/opts-bevy/src/camera/viewpoint/keys.rs:19-20`, which are UI adjust actions, not a pan input. So no camera code reads the steering input today (grep only; unverified by a run).

If the owner defers: the camera keeps its current behaviour.
