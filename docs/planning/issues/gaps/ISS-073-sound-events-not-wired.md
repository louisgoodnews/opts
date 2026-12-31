---
id: ISS-073
type: gap
title: "Sound events are not wired: announcements, mixer inputs, force feedback, squeal, scenery and AI gaps"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: M-0102
epic: null
blocked_by: []
relates_to: []
commits: [7ba888ed, 4f9ed6a7]
labels: []
created: 2026-11-26
updated: 2026-12-25
---

# ISS-073: Sound events are not wired: announcements, mixer inputs, force feedback, squeal, scenery and AI gaps

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-073 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor (audible; no crash) |
| **Milestone** | [M-0102](../../../src/roadmap/phase-4/M-0102.md) Sound Events and Force Feedback; also [M-0139](../../../src/roadmap/phase-4/M-0139.md) and [M-0140](../../../src/roadmap/phase-4/M-0140.md) |
| **Status** | in progress: scenery viewpoint gate in `7ba888ed`, vibration variables in `4f9ed6a7`; announcements, `Snd_*`, squeal and retarder have no code; desk research 2026-12-23, see Research below. |

## Problem

The sound engine and first slices of the player's, the scenery's and the AI vehicles' sounds run.
The event side of the script VM is not connected to the sound layer, so these stay open:

- announcements (`(T.F)` payloads) and the `Snd_*` mixer inputs;
- force feedback;
- brake squeal and retarder of AI vehicles (M-0140);
- scenery sounds: `[viewpoint]`, `[onlyone]`, eviction, and splines (no data).

## Evidence

- `crates/opts-game/src/player_sound.rs:13`: "announcements (`(T.F)` payloads), the `Snd_*` mixer
  inputs" listed as not built.
- `crates/opts-bevy/src/vehicle_script/system.rs:84`: "The events (sounds, announcements) wait for the
  sound layer".
- `grep -rli "force.feedback"` returns only `player_sound.rs` and `opts-sim/src/script/inputs/plan/output.rs`;
  `grep -rli squeal crates` returns nothing.
- `docs/src/roadmap/phase-4/M-0139.md`, `M-0140.md`, `M-0102.md` status lines.

## Next

1. Connect the script's sound and announcement events to the sound layer (one event path).
2. Add the `Snd_*` mixer inputs and the announcement playback.
3. Decide force feedback scope with the owner (it depends on the input work in M-0035).
4. Implement brake squeal and retarder from the AI configuration, then the scenery conditions and
   eviction.

## Done when

- A bus announcement plays in the game from its script event, with a recorded test.
- Each open item in M-0102, M-0139 and M-0140 is either built with a test or recorded as a decision.

## Research (2026-12-23)

Desk research note: [sound events, Snd_* inputs, scenery gates, squeal and retarder](../../../dev/research/iss073-196-sound-events-2026-12-23.md).

- Event path (section 2): the VM pushes name and kind only; the payload is dropped at `vm/external.rs:67-70`; the sound layer matches names against `[trigger]` lines. Silent caps at 256 per step (`system.rs:87`) and 64 per object (`scenery_runtime/scripts/run.rs:61`).
- Landed since 2026-11-26: scenery `[viewpoint]` gate (`7ba888ed`; its commit body says it was not compiled at that time) and `FF_Vib_*` (`4f9ed6a7`). Announcements, `Snd_*`, squeal and retarder have no code.
- `Snd_*` (section 3): three names documented; scripts write them, and nothing in the host reads them.
- Still open for the owner: brake squeal's data field (section 5.1, low confidence), retarder mode 5 (Q-AU06), `[onlyone]` and `[checkloading]` (parsed, never used) and clip eviction (no code).
- Open for an OMSI experiment: the announcement payload's missing-file and overlap behaviour (Q-EV-5, Q-EV-6).
