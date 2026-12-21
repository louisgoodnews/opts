# ISS-196: Passenger greeting: game-run check, spatial distance and voice licence (from M-0159 acceptance 2)

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | none; moved from [M-0159](../../src/roadmap/phase-16/M-0159.md), which closed 2026-12-21 by owner request |
| **Status** | open. Not Ready: three open questions below need an owner decision (rule 2). |
| **Area** | `opts-game` passenger greetings (`passengers/greeting.rs`, `passengers/feed.rs`); audio playback |
| **Decisions** | [0020](../../decisions/0020-m0159-voices-runtime-reference.md), [0029](../../decisions/0029-m0159-voice-rule.md) |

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
