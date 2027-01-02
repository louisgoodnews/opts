---
id: OPTS-296
type: task
title: "Implement one-shot trigger system and cockpit acoustics"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0027
epic: null
blocked_by: []
relates_to: []
commits: [ae188e84]
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-296: Implement one-shot trigger system and cockpit acoustics
## Description

Trigger switch, door and horn sounds with interior and exterior attenuation filtering. Event and edge one-shots, and the interior and exterior rooms, are done (M-0102). Tests verified passing on `master` on 2026-12-31 (`opts-game --lib player_sound` 6/6, `scenery_sound` 5/5).

Open: the cabin filter.

## Done when

- [x] The cabin filter is implemented for the trigger, door and horn sounds (`ae188e84`, `sound_logic/cabin.rs`; neutral gain, decision 0099).
- [x] A test covers the cabin filter (`player_sound::tests::filter`, `vehicle_sound::tests::horn`).

## Decision brief (2026-12-31)

**Question 1. Should outside sounds heard from inside the cabin get a cabin filter?**

The viewpoint rule already switches between interior and exterior sound sets (`docs/src/architecture/audio-system.md:131`), but the audio spec says a cabin filter for outside sounds "not yet" (`audio-system.md:110`) and that interior/exterior filtering is not modelled (`audio-system.md:45`, "milestone 4 of the list above").

**Options**
1. *Implement a simple attenuation/low-pass filter for outside sounds when the camera is inside.* Benefit: the cabin sounds right; the ticket's done-when is met. Cost: the filter parameters are not from OMSI; choosing them is a judgement. Risk: a wrong-sounding filter; needs a listening check.
2. *Defer until the OMSI audio experiment (`audio-system.md` §11) is run.* Benefit: values come from evidence. Cost: the experiment needs a person with OMSI. Risk: the item waits.
3. *Drop the cabin filter.* Benefit: no tuning. Cost: the interior feels wrong. Risk: user-visible.

**Recommendation: option 2 for the values, with option 1 as the interim.** Implement the filter structure with neutral default parameters, test that it is applied to outside sounds only when the camera is inside, and tune once the experiment has run. The `[3d]` fall-off is a related open item (`docs/planning/BOARD.md:174`, Q-AU01).

**If the owner defers:** outside sounds switch with the view but are not filtered; the ticket stays in progress.

**What the owner provides:** a yes to the interim filter with unverified parameters, or a commitment to run the OMSI experiment; a listening check.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Build the filter with neutral defaults; tune it after the experiment; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Closed (2027-01-02)

2027-01-02 swarm b11: done. The filter attenuates only; there is no low-pass and the loops are not filtered. The gain is 1.0 until the experiment of OPTS-277, and no listening check was made. Targeted `opts-game` tests passed (40 of 40 selected).
