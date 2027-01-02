---
id: OPTS-073
type: gap
title: "Sound events are not wired: announcements, mixer inputs, force feedback, squeal, scenery and AI gaps"
status: blocked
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
updated: 2027-01-02
---

# OPTS-073: Sound events are not wired: announcements, mixer inputs, force feedback, squeal, scenery and AI gaps

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-073 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor (audible; no crash) |
| **Milestone** | [M-0102](../../../src/roadmap/phase-4/M-0102.md) Sound Events and Force Feedback; also [M-0139](../../../src/roadmap/phase-4/M-0139.md) and [M-0140](../../../src/roadmap/phase-4/M-0140.md) |
| **Status** | blocked: the announcement has to play in the game (game run), and announcements have no code yet |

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

## Decision brief (2026-12-31)

**Question 1: Force feedback scope.** Description item 3 says it depends on the input work in M-0035. Landed so far: vibration variables (`4f9ed6a7`).
- A. Keep the `FF_Vib_*` outputs as read-only values now; defer the wheel output to M-0035. Benefit: matches what exists. Cost: no force feedback for the player yet. Risk: low.
- B. Full force feedback now. Benefit: complete. Cost: depends on M-0035, which is not done. Risk: high.
- C. Out of scope. Benefit: clear. Cost: a listed gap stays. Risk: low.

*Recommendation: A.* *If deferred:* the gap stays open; no change to the player.

**Question 2: Brake squeal data field and AI retarder mode 5 (Q-AU06).** The ticket rates the squeal data field as low confidence and mode 5 as open.
- A. Take a decision in M-0140 first, then code. Benefit: no guessing. Cost: owner time. Risk: low.
- B. Code now from the AI configuration. Benefit: faster. Cost: may be wrong. Risk: medium.
- C. Drop squeal. Benefit: smaller. Cost: a listed feature goes. Risk: low.

*Recommendation: A.* *If deferred:* no squeal or retarder sounds for AI buses.

**Question 3: `[onlyone]`, `[checkloading]` and clip eviction.** Parsed but unused, and no eviction code. Options: (A) implement; (B) record as out of scope for M-0102. *Recommendation:* B for now, unless the owner knows a bus content that needs them (unverified).

**Question 4: Announcement edge cases (Q-EV-5, Q-EV-6).** A missing file and overlapping payloads. The ticket says an OMSI experiment is needed. Options: (A) owner runs the experiment; (B) build a default (skip a missing file with a log line; let overlaps play together), then test against the experiment later. *Recommendation:* B now, A when the owner has the installation. *If deferred:* B is the default.

**Evidence read:** `OPTS-073` Evidence and Next; `crates/opts-game/src/player_sound.rs:13` (the not-built list, cited by ticket); `crates/opts-bevy/src/vehicle_script/system.rs:84` (comment, verified by grep); `crates/opts-world-load/src/traffic/ai_script/frame.rs:98` (comment, verified by grep); `raise()` in the script VM external module drops the payload (verified by reading the function).

**Owner needs:** Q1 and Q2 decisions; the experiment in Q4 only if wanted.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: `FF_Vib_*` stay read-only values; wheel output waits for M-0035; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: M-0140 decides the squeal field and retarder mode 5 before any code; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: `[onlyone]`, `[checkloading]` and eviction are out of scope for M-0102; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Decision 2027-01-02: Default: a missing file is skipped with a log line, and overlapping announcements play together; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: blocked, the announcement has to play in the game (game run), and announcements have no code yet. Checked on master: `crates/opts-game/src/player_sound.rs` still lists announcements and `Snd_*` inputs as not built. The first Done-when item needs a bus announcement heard in the game with a recorded test; the second needs M-0102, M-0139 and M-0140 items built or recorded (Q1 to Q4 are decided in decision 0099).
