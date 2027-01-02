---
id: OPTS-012
type: bug
title: "Tunnel and spatial-zone detection never runs in play"
status: blocked
resolution: null
priority: high
severity: major
milestone: M-0115
epic: null
blocked_by: []
relates_to: []
commits: [cd2ccceb, 4bcfe9e4]
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-012: Tunnel and spatial-zone detection never runs in play

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-012 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (correctness) |
| **Milestone** | [M-0115](../../../src/roadmap/phase-11/M-0115.md) Tunnel Detection and Spatial Zones |
| **Feature audit** | FEAT-06 in [feature-audit-2026-11-18](../../../audit/feature-audit-2026-11-18.md) |
| **Status** | blocked: needs a game run: `zones.query` returning the Spandau sections in play and the on-screen overlay check. |

## Problem

`sync_tile_zones` calls `detect_tile_zones(tile, &[])` with an empty spline list (`crates/opts-game/src/in_game/omsi_world/tile/zones.rs`, lines 14-22). Every tile therefore has no zones. The zone overlay (Shift+F12) and `zones.query` answer empty in play.

The covered-section thresholds (3.5 m height, 2.0 m width, 15 m length, `crates/opts-bevy/src/spatial_zones/ceiling.rs`, lines 16-20) are tested only on constructed profiles. No real tunnel was measured.

## Sequencing

Start only after [M-0164](../../../src/roadmap/phase-17/M-0164.md) (Help table, branch `agent/feature-gap`) is merged to `master`. The two branches touch different files, but the owner asked for this order.

## Work

1. **Feed the splines.** Pass the parsed splines from the tile loader into `detect_tile_zones` where `sync_tile_zones` runs. Check which spline type the loader already parses (the `.sli` reader, see M-0115 notes) before adding a parser.
2. **Test on a real tile.** A test loads one real tile from the installed map data and asserts that at least one zone is found in the known tunnel, and none on a tile without a tunnel. It must fail when the feed is removed. Do not commit map files (copyright; see the guardrails).
3. **Label one real tunnel.** The board names the Spandau U-Bahn. Record the measured height, width and length of its sections, in prose and numbers, and compare them with the thresholds. Change a threshold only with that evidence, and record the change.
4. **Update the M-0115 card and the board** in the same commit, with the commit hash.

## Done when

- `zones.query` returns sections for a real tunnel in play.
- A test fails when the feed is removed.
- The thresholds are checked against one labelled tunnel, and the result is on M-0115.

## Finding (step 1, 2026-11-22)

- The `.sli` reader (`opts_core::formats::scenery::SplineProfile::parse`) already parses the graphical profiles
  with points (`x` across, `z` height). Nothing was missing from the parser.
- The tile loader already keeps the placed splines: `tile/zones.rs` was the only place that dropped them. `begin`
  (`tile_build/begin.rs`) stores each tile's `[spline]` list in `WorldLoadJob::tile_splines`, and `WorldLoadJob::sli`
  parses each profile once (cached). `sync_tile_zones` ignored both and passed `&[]` to `detect_tile_zones`.
- So the drop was a single call site, not a missing parser: `reconcile(..., |tile| detect_tile_zones(tile, &[]))`.

## Change (step 2)

- `tile/zones.rs`: `tile_zones(tile, splines, origin, profile_of)` builds the `SplineCandidate`s and calls
  `detect_tile_zones`. It reads only splines of at least 15 m that are not overhead-line profiles. `sync_tile_zones`
  now takes `ResMut<WorldLoadJob>` and passes the tile's splines, its tile origin and `WorldLoadJob::sli`.
- Frame: the candidate ends are `spline_pose` plus the tile origin with north as `-z` (the extrusion's Bevy frame,
  which the sampler reads). The old comments said `y` is north; corrected in `spatial_zones/model.rs` and `ceiling.rs`.
- `spatial_zones/registry.rs`: `reconcile` takes `FnMut` (the job's `sli` cache needs `&mut`).
- No threshold changed (3.5 m, 2.0 m, 15 m, still provisional).

## Tests (step 3)

- `tile/zones_tests.rs` (in-code tile and spline, no install needed):
  `a_roofed_spline_of_the_tile_reaches_the_detector_and_sits_in_the_bevy_frame` checks that the roof reaches the
  detector and the box sits at the expected Bevy coordinates for a non-zero tile origin.
  `only_long_non_overhead_splines_are_read_and_a_missing_profile_gives_no_zone` checks the pre-filter and the
  unreadable-profile path.
- Removal check (feed cut: `detect_tile_zones(tile, &[])` inside `tile_zones`, the dedicated target dir):
  `a_roofed_spline_of_the_tile_reaches_the_detector_and_sits_in_the_bevy_frame ... FAILED`,
  `assertion `left == right` failed: the feed must hand the roof to the detector` at `zones_tests.rs:62`.
  Restored: the same test passes (run below). The first removal run used the shared target dir and the
  `opts-bevy` artefact there was stale (it rejected the `FnMut` closure); the check was repeated in a dedicated
  target dir (`opts-scratch/target-tunnel-zones`) with the same FAILED result.
- Test run (final, dedicated target dir): `CARGO_TARGET_DIR=.../opts-scratch/target-tunnel-zones cargo-lowmem.sh test -p opts-game zones -- --nocapture`:
  `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 754 filtered out; finished in 0.00s`; the stderr line
  `OMSI_PATH not set; skipping` is the real-data test.
- `tile/zones_data_tests.rs`: `berlin_spandau_covered_track_gives_zones_from_the_installed_tiles` reads every
  `maps/Berlin-Spandau/tile_*.map` under `OMSI_PATH` and expects at least one zone. Without `OMSI_PATH` it prints
  `OMSI_PATH not set; skipping` and passes. It has not run on real data (no installation in this environment).

## Outcome (2026-11-22)

- Fixed: the tile loader feeds the parsed splines into the detector, so the zone overlay and `zones.query` can now
  return zones in play, given a covered spline in the loaded tile. This is the feed only.
- Not done: the real-data check (needs `OMSI_PATH`), the labelled tunnel and the threshold comparison (step 3 of the
  Work list). The brief names the "Spandau U-Bahn", but the census (`spatial-zones.md`) finds no U-Bahn tunnel in
  Berlin-Spandau: its only covered profile is the S-Bahn `rail_wood_S49_tunnel.sli` (ceiling at 6 m, 120 m). The
  label should use that S-Bahn track, or the owner names another tunnel.
- Thresholds: unchanged; no measured evidence from real data in this run.

## Real-data check (2026-11-22, `agent/tunnel-real-data`)

- Run: `OMSI_PATH="/…/steamapps/common/OMSI 2"`, `cargo test -p opts-game zones -- --nocapture`. The test ran and did
  not skip. Summary: `Berlin-Spandau: 329 tiles, 2 covered-spline zones`; `berlin_spandau_covered_track_gives_zones_from_the_installed_tiles ... ok`;
  `test result: ok. 3 passed; 0 failed`. Log: `opts-scratch/work/tunnel-real/run1-real.log`.
- Covered sections: the only roofed profile on the map is `rail_wood_S49_tunnel.sli` (ceiling 6.00 m, half-width 2.60 m) on
  `tile_2405_11277.map`, four placed instances: spline 2700263 (80 m), 2700266 (20 m), 2700265 (10 m), 3224975 (10 m).
  The rule gives a zone for the two 15 m and longer ones (2 zones). The census figure of 120 m is the four instances together.
  No U-Bahn tunnel is found on the map. Labels: `docs/dev/research/iss012-berlin-spandau-labels.md`.
- Thresholds: unchanged. Against this tunnel the height (6.00 m vs 3.5 m) and width (5.2 m vs 2.0 m) pass with margin; the
  length does not: the two 10 m pieces of the same profile fall below 15 m. Whether they are roofed in the game is not
  verified, so this is evidence to check, not a reason to change 15 m. The nearest tall non-tunnel profile
  (`grenzmauer75_01.sli`, 3.74 m) is a wall, rejected by the width test.
- Removal check: the feed was cut at the real-data test's `tile_zones` call (empty spline list). Result:
  `berlin_spandau_covered_track_gives_zones_from_the_installed_tiles ... FAILED`, `panicked at zones_data_tests.rs:52:5`:
  `the covered S-Bahn track gives no zone`; `Berlin-Spandau: 329 tiles, 0 covered-spline zones`. File restored
  (`git checkout`), and the rerun passes. Log: `opts-scratch/work/tunnel-real/run2-feed-removed.log`.
  Gap: the cut at `sync_tile_zones` (passing `&[]` into `tile_zones`) is not caught by this test; it calls `tile_zones` directly.

Done-when status:

- `zones.query` returns sections for a real tunnel in play: not met (no game run in this check).
- A test fails when the feed is removed: met for `tile_zones` input (FAILED above). Met for the loader call site too (2026-11-23, below).
- Thresholds checked against one labelled tunnel, result on M-0115: met in part (the comparison is in the labels file and M-0115 card); the label is by profile, not by eye.

Still open: the thresholds (15 m and the 10 m pieces), precision and recall on the labelled set of the other two maps, the
on-screen overlay check, and the `sync_tile_zones` feed test (done 2026-11-23, below).

## Call-site test (2026-11-23, `agent/tunnel-2`)

- `tile/zones_system_tests.rs` runs `sync_tile_zones` (the system) in a Bevy app with a real `WorldLoadJob` (`job::test_support::job_for_tests`) whose tile (0, 0) is resident and holds a covered spline. A 40 m spline gives one zone in `ZoneRegistry`; a 10 m spline gives none. The `.sli` roof is written under the test binary's folder, not /tmp.
- Removal check: the feed in `sync_tile_zones` replaced by an empty spline list. `sync_tile_zones_gives_the_covered_spline_zone_to_the_registry ... FAILED` (`left: 0`, `right: 1`, `zones_system_tests.rs:56`). Restored byte-identical; the test passes again. Logs: `opts-scratch/work/removal-check.out`, `tunnel2-removed.log`, `tunnel2-restored.log`.
- Real-data test re-run the same day (`OMSI_PATH` set): 329 tiles, 2 covered-spline zones, ok.
- Thresholds: unchanged. The 15 m decision is on M-0115 (keep; the 10 m pieces are not shown to be roofed in game).
- Still open: the labelled second and third maps, precision and recall, the on-screen check.

## Labelled set, second and third maps (2026-11-23, `agent/iss012-thresholds`)

- Labels by profile (roof run, the 2026-11-17 candidate lists), table in [iss012-berlin-spandau-labels.md](../../../dev/research/iss012-berlin-spandau-labels.md). Recall of the 15 m rule: 7 of 12 roofed placements, 91 % of their length (acceptance 95 %). All five misses are 10 m placements. Precision 7 of 7, but no roofed non-tunnel placement exists on these maps to test against.
- Threshold: unchanged. Recommendation for the owner (decision open): a 10 m minimum fits this set, but lowering needs a precision test on bridges, canopies or station roofs from another map.
- Not done: the in-game check; the heights were not re-read in this run (the scratch probe was queued behind the shared build lock and stopped).

## Decision (2026-11-24)

Decision 2026-11-24 (owner decision, taken by the lead on the owner's instruction): keep the 15 m minimum length (constant unchanged). Recall on the labelled set is 58 % by count and 91 % by length (criterion 95 %), so the criterion stays open and is not waived. The known misses are covered sections of 10 m, which the rule does not detect. Precision is not measured (no roofed non-tunnel placement is labelled). Reopen when a labelled map with bridges, canopies or station roofs exists, or if a threshold change is proposed; the change then needs a new labelled comparison.

## Decision brief (2026-12-31)

Prepared from the ticket, `docs/dev/research/iss012-berlin-spandau-labels.md`, and the code paths below. The open work is a threshold question and two game checks.

### Q1. Should the 15 m minimum length be lowered to 10 m?

- **Options**
  - A. Keep 15 m (the 2026-11-24 owner decision). Benefit: no new false zones on untested roofs. Cost: 10 m covered pieces stay undetected (5 of 12 roofed placements missed, about 9 % of roofed length lost). Risk: low; the gap is known and recorded.
  - B. Lower to 10 m now. Benefit: recall rises to cover the known misses on the labelled set. Cost: precision is unmeasured; no roofed non-tunnel placement is labelled. Risk: bridges, canopies and station roofs may become zones.
  - C. Keep 15 m and add a third labelled map with bridges, canopies or station roofs, then decide. Benefit: the only way to measure precision. Cost: labelling effort and a game install of that map. Risk: none beyond time.
- **Evidence**
  - Ticket lines 137-145 and 143-145 (labelled set, recall 58 % by count, 91 % by length against a 95 % criterion; the decision).
  - Zone feed at `crates/opts-world-load/src/tile/zones.rs:65` (`tile_zones`) and `:89` (call to `detect_tile_zones`). The ticket cites an older path (`crates/opts-game/.../tile/zones.rs`), which no longer exists; verified 2026-12-31.
  - Thresholds at `crates/opts-bevy/src/spatial_zones/ceiling.rs:16-20`: cited by the ticket, **unverified** in this pass.
- **Recommendation: C, with A in force meanwhile.** The evidence does not support a lower threshold without precision data. Keep 15 m.
- **If the owner defers:** the current state stands: zones on the S-Bahn track of Berlin-Spandau (2 zones), 10 m pieces undetected. Nothing gets worse.
- **Owner provides:** a decision to keep 15 m (already taken; confirm it), and, if C is chosen, a third map with bridges, canopies or station roofs on the owner's install.

### Q2. Which tunnel is the reference label?

- **Options**
  - A. Accept the Berlin-Spandau S-Bahn covered track (`rail_wood_S49_tunnel.sli`, ceiling 6.00 m, half-width 2.60 m) as the label. Benefit: it exists and was measured against the thresholds. Cost: it is not the U-Bahn the board names.
  - B. Name another tunnel the owner knows (with a tile reference). Cost: a new research pass.
  - C. Drop the labelled-tunnel step and keep the thresholds on the existing labels.
- **Recommendation: A.** The census finds no U-Bahn tunnel on the map; the S-Bahn track is the only roofed profile. Record the correction on the board.
- **If the owner defers:** the board keeps a wrong label.
- **Owner provides:** confirmation of A or B.

### Q3. In-game checks still open

- Does `zones.query` return the S-Bahn zones in play, and do the 10 m pieces look roofed in the game? Recommended: one cab or external capture at tile 2405_11277 with `sim.get` output.
- **Owner provides:** one game session at Berlin-Spandau.

**Index hand-off:** the three most important items are Q1 (keep 15 m, confirmed), Q2 (label choice) and Q3 (one game check).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep 15 m; label a third map with bridges, canopies or station roofs before any change; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: The covered S-Bahn track of Berlin-Spandau is the reference label; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: One capture at tile 2405_11277 with `zones.query` output; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Blocked (2027-01-02)

2027-01-02 swarm b01: blocked, needs a game run. Checked on `master` (`f061d33e`): the feed and its loader-call-site tests are there (`cd2ccceb`, `4bcfe9e4`, `crates/opts-world-load/src/tile/zones.rs`), and the threshold comparison against one labelled tunnel is on M-0115. Open: Done when point 1 (`zones.query` for a real tunnel in play, one capture at tile 2405_11277, decision 0099 Q3). The third labelled map (Q1) is only needed before a threshold change.
