---
id: ISS-296
type: task
title: "Implement one-shot trigger system and cockpit acoustics"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0027
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-296: Implement one-shot trigger system and cockpit acoustics
## Description

Trigger switch, door and horn sounds with interior and exterior attenuation filtering. Event and edge one-shots, and the interior and exterior rooms, are done (M-0102). Tests verified passing on `master` on 2026-12-31 (`opts-game --lib player_sound` 6/6, `scenery_sound` 5/5).

Open: the cabin filter.

## Done when

- [ ] The cabin filter is implemented for the trigger, door and horn sounds.
- [ ] A test covers the cabin filter.
