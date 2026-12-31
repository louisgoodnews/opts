---
id: ISS-196
type: task
title: "Passenger greeting: game-run check, spatial distance and voice licence (from M-0159 acceptance 2)"
status: in-progress
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-21
updated: 2026-12-29
---

# ISS-196: Passenger greeting: game-run check, spatial distance and voice licence (from M-0159 acceptance 2)

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | none; moved from [M-0159](../../../src/roadmap/phase-16/M-0159.md), which closed 2026-12-21 by owner request |
| **Status** | in progress: spatial playback at `door_world` with `Distance::new(1.0, 41.0)` implemented 2026-12-29 per decision 0088; open: dated game run and voice-file licence (owner). |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Area** | `opts-game` passenger greetings (`passengers/greeting.rs`, `passengers/feed.rs`); audio playback |
| **Decisions** | [0020](../../../decisions/0020-m0159-voices-runtime-reference.md), [0029](../../../decisions/0029-m0159-voice-rule.md) |

## Summary

M-0159 acceptance 1 is met on `master` (first slice `f65b84f1`; `crates/opts-game/tests/passenger_greeting.rs` tests the clip choice for a pack, the fallback folder and the tone cue). Acceptance 2 was not met and is carried here:

> Dated run: a boarding plays one greeting at the expected distance.

## Open work

1. **Game-run check.** Board a passenger in a game session on a map whose ticket pack has a voice folder, and record the greeting with the date and the map name.
2. **Spatial playback.** Playback is not spatial yet (`BOARD.md`, M-0159 notes). The distance criterion cannot be checked until the greeting has a position.
3. **Voice-file licence.** Confirm the licence of the installed voice files before they are used in the shipped game.

## Owner questions

1. Does "distance" in the criterion mean spatial audio (a source at the passenger's position, attenuated with distance), or a different expected distance?
2. Who confirms the licence of the voice files, and what licence is acceptable?

## Acceptance

Not yet testable. Once question 1 is decided, write the criteria: the greeting plays once per boarding; its level follows the distance rule chosen; the dated game-run record is in the board line; the licence check is recorded.

---

*Source: M-0159 triage, 2026-12-21.*

## Research (2026-12-23)

Desk research note: [sound events, Snd_* inputs, scenery gates, squeal and retarder](../../../dev/research/iss073-196-sound-events-2026-12-23.md).

- The greeting is non-spatial today (`passengers/greeting.rs:44-46`, no `.spatial` and no `Transform`).
- Smallest change (section 6.4): pass `PassengerRig::door_world(entry, frames)` (`passengers/rig/doors.rs:56`) into the greeter, add `.spatial(Distance::new(1, 41))` and a `Transform`. Keep the `1/max` Bevy scale (`opts-audio/src/engine.rs:95`).
- Engine: Bevy 0.20.0 with rodio 0.22.2 (`Cargo.lock:642`, `:7243`). Bevy's public source says spatial audio is stereo panning only; rodio applies `min(1, 1/d²)` per ear (section 6.3).
- Distance rule and tests proposed (section 6.6): reference 1 m, inverse-distance fall-off, 41 m max. Speech level at 1 m is only snippet-level (section 6.5), so the calibration is open.
- Still open for the owner: the meaning of "distance" in acceptance 2, the voice-file licence, and the game run (G5, G6), which was not done here.

## Research (2026-12-24)

Desk research note: [greeting playback, spatial options and licence](../../../dev/research/iss196-2026-12-24.md). The greeting is non-spatial (`greeting.rs:45-46`); the door position and spatial API exist to add it, and the owner must define "distance" and the voice licence.
