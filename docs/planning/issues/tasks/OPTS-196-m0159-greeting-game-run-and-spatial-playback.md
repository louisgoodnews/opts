---
id: OPTS-196
type: task
title: "Passenger greeting: game-run check, spatial distance and voice licence (from M-0159 acceptance 2)"
status: blocked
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
updated: 2027-01-02
---

# OPTS-196: Passenger greeting: game-run check, spatial distance and voice licence (from M-0159 acceptance 2)

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | none; moved from [M-0159](../../../src/roadmap/phase-16/M-0159.md), which closed 2026-12-21 by owner request |
| **Status** | blocked: the dated game run needs the game with a map and voice pack, and the voice-file licence is an owner licence check. |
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

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket, decision 0088 and the code. The distance question is answered by 0088 and the spatial playback is in code. Two items remain for the owner: the dated game run and the voice-file licence.

**Stale premise (verified).** The desk note and the brief in the decisions memo say the greeting is non-spatial at `greeting.rs:44-46`. That is out of date. The greeter takes the door position (`crates/opts-game/src/passengers/feed.rs:117` passes `rig.door_world(entry, frames)`, verified), and `greet` creates a spatial emitter with reference and maximum distances (`crates/opts-game/src/passengers/greeting.rs:37`, `:53-57`, with `GREETING_REF_DISTANCE_M = 1.0` at `:17` and `GREETING_MAX_DISTANCE_M = 41.0` at `:19`, verified).

### Question 1. What does "distance" mean in acceptance 2?

Decided by decision 0088 (accepted): spatial playback, a source at the door, 1 m reference, 41 m maximum, inverse-distance fall-off. **No further decision is needed.** The calibration of the level at those distances is not decided; the owner can accept the defaults after the game run.

### Question 2. Licence of the voice files

- **(A) Confirm the licence of the installed voice files in writing, with the licence text kept in the repository's notes, before any shipping** (recommended). Benefit: a clear legal basis. Cost: owner time; may need a licence from the source. Risk: voices cannot ship until done.
- **(B) Ship without the voice files** (tone cue only, which the code already plays, `greeting.rs:44-46`). Benefit: no licence question for release. Cost: less feature. Risk: none.
- **(C) Replace the voices with recordings the project owns.** Cost: recording. Risk: time.

**Recommendation: (B) for any release until (A) is complete.** **If the owner defers:** the development build can keep the voices; the release cannot.

**Owner provides:** the licence decision and the licence file.

### Question 3. Dated game run

A passenger boards in a game session on a map whose ticket pack has a voice folder; the date, the map name and the distance at which the greeting plays are recorded in the board line. **Owner provides:** the run and the record.

**Evidence gaps.** Calibration values and the game run were not verified; the code build was not run.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Decided by record 0088; the defaults stay; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Confirm the licence in writing; releases ship without the voice files until then; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: A dated game run; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Blocked (2027-01-02)

2027-01-02 swarm b09: blocked, the dated game run needs the game with a map and voice pack, and the voice-file licence is an owner licence check.
