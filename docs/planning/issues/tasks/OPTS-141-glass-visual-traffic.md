---
id: OPTS-141
type: task
title: "Visual check: AI traffic vehicles with and without AO"
status: blocked
resolution: null
priority: high
severity: null
milestone: M-0176
epic: null
blocked_by: []
relates_to: []
commits: [1d1c1aa5, 06c8bbcc]
labels: []
created: 2026-12-05
updated: 2027-01-02
---

# OPTS-141: Visual check: AI traffic vehicles with and without AO

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | blocked: the owner's look at the van and Civic pairs is open |

## Problem

The glass copies on AI traffic (OPTS-138) have no visual check yet. The camera must be placed on a real AI vehicle, and `traffic.dump` gives its position in a different frame from the camera (`vehicle.get` / `camera.teleport`).

## Story 1.1: the coordinate conversion

- [x] Find the mapping from `traffic.dump` agent (x, y) to the camera's frame. Done 2026-12-04: agent (x, y) is local to the 300 m tile, so world = tile × 300 + local (here tile (6, 16); the player's local position is (141.2, 141.7)). Checked: a camera 12 m west of agent 13 (world 1977.7, 4952.5), facing east, shows vehicles on the road ahead, including a white van at the expected place.
- [x] Record the mapping in `docs/dev/` next to the traffic tooling. Verified by: the note exists and names the two frames. Done 2027-01-02: [traffic-dump-frames.md](../../../dev/traffic-dump-frames.md) (`06c8bbcc`). The tile in the formula is the session's start tile, not the agent's tile.

## Story 1.2: the check

- [x] Place the camera 12 to 15 m from an AI bus or car in the road. Done: the white van, screenshot `m0176/tiletest/ahead-on.png`.
- [x] Compare the vehicle's windows with AO on and off. Done: van window crop (1290, 405, 130 × 70 px): AO on luma 0.469, sharpness 0.159; AO off luma 0.477, sharpness 0.170. No brightening or speckle. Whole frame differs by 2.0 %, the ground and shadows darkening as expected. One vehicle, one pose, one run.
- [x] Second vehicle, grey Honda Civic about 10 m ahead, seen from behind (pose: camera 2005.0, 5064.2, 24.5, yaw 90, pitch -3; `m0176/tiletest2/ahead-on.png`, `ahead-off.png`). Measured on the same crops, AO on against AO off:
  - Glass (850, 458, 200 × 40 px): luma 0.454 against 0.222, sharpness 0.0126 against 0.0059. The glass brightens and gets noisier, the same symptom as OPTS-136 on the bus.
  - Road (300, 780, 250 × 120 px, opaque): luma 0.250 against 0.339. The road darkens as AO should.
  - Trunk crop (850, 575, 200 × 50 px) is not used: it contains the white number plate.
  - VOID: the rerun in `m0176/master-rerun/` used `~/cargo-targets/opts/release/opts-game`, a stale binary, not the master build. Its numbers (van window luma 0.417 against 0.259, sharpness 0.162 against 0.037) say nothing about master and must not be cited. The wrapper builds into `~/cargo-targets/opts-wt-<worktree>/`, so the scripts must point there.
  - Probe result (worktree build of master plus a temporary log, `m0176/probe3/game.log`, AO on, one run, not committed): 105 glass decisions. 67 got the copy. 38 were skipped for a runtime binding: about 25 `Envir_Brightness` alpha parts (mostly 4 to 8 vertices, which look like window panes), 13 `AI_Light` light-map parts (large meshes, 80 to 7386 vertices), and 2 others. Whether the van's window is one of the skipped panes is not yet shown, since the log has no position.
  - Same-traffic pair (`m0176/pair/`, one game session, AO on then off, so the traffic is identical; the build is master plus uncommitted probes): the ZOLL van (T6 unit, `Polizei/T6`) is in both frames. Its rear window (885, 398, 70 × 40 px): AO on luma 0.265, sharpness 0.0052; AO off luma 0.267, sharpness 0.0070. Body crop (862, 450, 110 × 30 px): mean difference 0.004. The road (300, 780, 250 × 120 px) darkens with AO on (0.271 → 0.250), so AO is active. The van's glass shows no brightening or speckle on this build. Its copied glass parts (90 and 195 vertices) got the copy; the 4789-vertex `AI_Light` part was skipped and is body or light, not glass.
  - Second same-traffic pair (`m0176/pair2/`, same build): the nearest vehicle is a white Civic ahead. Rear glass (895, 448, 95 × 22 px): AO on luma 0.542, sharpness 0.0727; AO off luma 0.544, sharpness 0.0715. Body crop (880, 500, 120 × 30 px): mean difference 0.003. The road darkens with AO on, and the whole frame differs by 1.7 %. The Civic passes too. This replaces the earlier Civic reading, which came from the unidentified build.
  - Result: the van and the Civic both pass. The earlier brightening readings came from different vehicles or the void build. Still open: other traffic models in the same frames and the 38 skipped glass parts, which the paired method can check on more vehicles.
  - Pane probe (`m0176/probe4/game.log`, AO on, uncommitted): the alpha system logged 20 glass panes, all at one position, (141.2, 23.1, −141.7), which is the player's own bus origin. No van pane was logged. So the van's panes did not reach the alpha path as glass, and the hypothesis that the van is an alpha-bound pane is not confirmed. Parts of one vehicle share the root position, so the log cannot separate them further.
  - Research (subagent, read-only): option 1 recommended: change the gate in `glass_copy.rs:24-27`, let `vehicle_alpha_scale_system` also scale the copy, add tests in `crates/opts-bevy/tests/ai_variables/glass.rs`. The same research found a pre-existing gap: once the alpha system clones a window's material, look changes from `sync_glass` no longer reach that window (`glass/sync.rs:37-72`). That gap exists whichever option is chosen.
  - Why option 1 is not a small change: `vehicle_lights/alpha.rs` (`vehicle_alpha_scale_system`) queries `MeshMaterial3d<StandardMaterial>`, clones the standard material into a private copy on first use, and sets its alpha. A part that binds the glass copy has no standard-material component, so the system would stop fading it: a night-window regression. Option 1 therefore needs both handles to get a private copy and the same alpha, with the binding carrying the extension handle. Needs its own work item and tests.
  - Superseded hypothesis: the copy skip for `[alphascale]` panes (`Envir_Brightness`) explains the traffic speckle. Not supported. In the two same-traffic sessions (`m0176/pair/game.log`, `pair2/game.log`) all 21 alpha-skipped glass decisions come before the first traffic unit line, so they belong to the player's bus. Every skipped glass part on a traffic vehicle is a light-map part (`AI_Light`; T5, Sprinter, T6, Feuerwehr, A4 Taxi, Touran). Option 1 would not help traffic glass as the probe shows it. The skipped traffic panes are the open question now.
  - Earlier next step (done): a probe build (`tracing::info!` "OPTS-141" in `glass_copy_of`, not to be committed) run from `~/cargo-targets/opts-wt-m0176-glass-coverage/release/`, to read the copy decision for each glass part of the traffic vehicle.
- [ ] Look at the pair with the owner before closing. Verified by: the owner's answer.

## Done when

- All stories above are checked, the owner has looked, and the gates pass.

## Research (2026-12-24)

Desk note: [../research/iss141-2026-12-24.md](../../../dev/research/iss141-2026-12-24.md). Covers the coordinate frames, the recorded same-traffic pairs, the glass-copy gate and the alpha and sync gap, with four options. The owner's look and the skipped traffic panes stay open.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Priority high. Evidence: Story 1.1, 1.2, the Research section and the measurements in the ticket (read). Code pointers from the ticket (`glass_copy.rs:24-27`, `vehicle_lights/alpha.rs`, `glass/sync.rs:37-72`) were not re-read in this pass (unverified). The research option set is summarized in `docs/dev/research/iss141-2026-12-24.md` (named, not opened).

Open questions: 3.

### Q1. Is the traffic glass check done for now (two passing pairs), or does it need the larger change (option 1)?

The ticket records two same-traffic pairs passing (ZOLL van and white Civic): no brightening or speckle with AO on. The 38 skipped glass parts (light-map and alpha parts) are not explained.

- **(a) Close the traffic check on the two pairs; open a new issue for the 38 skipped parts and for the pre-existing sync gap.** Benefit: the verified result stands; the larger work is separate. Cost: one new ticket. Risk: the skipped parts stay unknown until the new ticket.
- **(b) Do option 1 now (change the gate in `glass_copy.rs:24-27`, scale the copy in `vehicle_alpha_scale_system`, add tests).** Benefit: covers the skipped parts. Cost: the research says this is not small and causes a night-window regression risk unless both handles get a private copy. Risk: high for this milestone.
- **(c) Keep the ticket open until more vehicles are paired.** Benefit: more evidence. Cost: time; the paired method works and is slow.
- **Recommendation: (a).** The ticket's own probe says option 1 would not help the traffic glass it measured (the skipped traffic parts are light-map parts). **If deferred:** the ticket stays open at high priority with the two passes recorded.
- **Owner needs to provide:** the choice (a), (b) or (c).

### Q2. Look at the van and Civic pair with the owner before closing (Story 1.2 last box, and "Done when").

- **Recommendation:** the owner looks at the two pairs (`m0176/pair/`, `m0176/pair2/` in the ticket) and confirms. **If deferred:** the ticket cannot close.
- **Owner needs to provide:** the look, and the answer.

### Q3. The coordinate-mapping note (Story 1.1, last box).

The mapping (agent x, y is local to the 300 m tile; world equals tile times 300 plus local) is recorded only in the ticket. The box asks for a note in `docs/dev/`.

- **Recommendation:** agent writes the note in `docs/dev/` next to the traffic tooling; no decision needed. **If deferred:** the mapping lives only in the ticket.
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1 first: it decides whether the ticket closes or becomes the larger change.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The two passing pairs are enough; the 38 skipped parts and the sync gap get a ticket; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
  Follow-up: [OPTS-362](OPTS-362-glass-traffic-skipped-parts-and-sync-gap.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Look at the two pairs and confirm; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: An agent writes the mapping note in `docs/dev/`; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

2027-01-02 swarm b07: blocked, the owner has to look at the two same-traffic pairs (decision 0099, OPTS-141 Q2, left open); the skipped parts and the sync gap are OPTS-362
