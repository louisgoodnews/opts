# 0088: OPTS-196: the greeting's "distance" is spatial, with a 1 m reference and a 41 m maximum; the voice licence and the game run stay open

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-196](../planning/issues/tasks/OPTS-196-m0159-greeting-game-run-and-spatial-playback.md); `crates/opts-game` passenger greetings (`passengers/greeting.rs`, `passengers/feed.rs`); decisions [0020](0020-m0159-voices-runtime-reference.md) and [0029](0029-m0159-voice-rule.md)

## Context
The greeting is non-spatial today (`passengers/greeting.rs:44-46`, no `.spatial` and no `Transform`). Acceptance 2 of M-0159 asks that a boarding plays one greeting "at the expected distance", which the owner must define. The door position exists (`PassengerRig::door_world`, `passengers/rig/doors.rs:56`), and the audio engine has a spatial API. The memo of 2026-12-27 recommends option A.

## Options
- **A.** Spatial: the source sits at the passenger's door; the level falls with distance, reference 1 m, maximum 41 m. Medium cost.
- **B.** Another fixed distance with no spatial source. Low cost; does not give a distance.
- **C.** No delivery until the licence is cleared. Keeps the work on hold.

## Decision
Option A. "Distance" in acceptance 2 means spatial playback: the greeting comes from the passenger's door, with the reference distance 1 m and the maximum 41 m, and inverse-distance fall-off. Calibration of the level is open.

The voice-file licence is not decided. It is a legal check that the owner or a named reviewer confirms, and it is needed before the files ship (acceptance 3 of the ticket).

## Consequences
- The next code step: pass `PassengerRig::door_world` into the greeter, add `.spatial(Distance::new(1, 41))` and a `Transform` (the research note, section 6.4). No code is written here.
- The game run (date, map, one greeting per boarding) is open and needs a run.
- The licence of the installed voice files is open. Until it is confirmed, the files are not shipped.
