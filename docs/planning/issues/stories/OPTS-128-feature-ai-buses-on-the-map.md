---
id: OPTS-128
type: story
title: "Feature: AI buses on the mini map and the full-size map"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [caf982db, ca4f8e64, 846cea3f, 8f7c9ebf]
labels: []
created: 2026-11-30
updated: 2027-01-02
---

# OPTS-128: Feature: AI buses on the mini map and the full-size map

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-128 (owner story, 2026-11-30) |
| **Severity** | feature (player-visible; no change to the simulation) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: stage 5 needs a release-build redraw measurement in the game, a full workspace test run and an in-game visual check |

## Story (owner, verbatim)

"AI buses should be visible on the minimap and map menu as dots with an arrow within and (in map
menu) on hover should display timetable data (course), current line and destination."

## Problem

Scheduled AI buses (the buses that drive timetable runs) are drawn on both maps today as small
filled arrows in the route colour (`docs/src/architecture/scheduled-traffic.md:63`). They have no
dot under the arrow, the map menu gives no information on hover (there is no pointer picking on
either map), and the timetable data the hover needs (line, destination, course) is not kept per bus:
it is dropped after the run leaves the active list (`crates/opts-world-load/src/traffic/scheduled.rs:31-41`,
`crates/opts-world-load/src/traffic/scheduled/plan/candidate.rs:28-30`).

## Goal

1. Each AI bus (scheduled) shows as a dot with a heading arrow on the mini map, within the visible
   radius.
2. The same on the full-size map ("map menu", F6).
3. On the full-size map, hovering a bus shows its timetable course, current line and destination.

Research and availability of each field: `docs/dev/research/ai-bus-map-2026-11-30.md`.

Availability of the hover fields (scheduled bus; unscheduled bus has none of them):

| Field | State | Evidence |
| :--- | :--- | :--- |
| Position, heading | available now | `crates/opts-world-load/src/traffic/state.rs:49`, `crates/opts-traffic/src/agent.rs:159` |
| Current line | change (store the schedule per bus) | `crates/opts-omsi-timetable/src/model.rs:52`; `scheduled.rs:31-41` |
| Destination | change (same) | `crates/opts-omsi-timetable/src/model.rs:50` |
| Course (stops with times) | change (same) | `crates/opts-omsi-timetable/src/model.rs:26-40` |
| Next stop | change (engine stops or run phase) | `crates/opts-traffic/src/agent.rs:85`; `crates/opts-traffic-schedule/src/lib.rs:52` |
| Unscheduled (random) bus | not available (only a pool group name) | `crates/opts-world-load/src/traffic.rs:74`, `traffic_variant/groups.rs:15` |

## Owner decision (2026-11-30, binding)

The dots and the hover cover **scheduled buses only** (the buses that drive timetable runs). Unscheduled
(random) buses are not shown on the minimap or the map menu, and get no hover. This answers Q2 and
makes Q3 moot. Q10 (per-bus delay in the hover) is still open.

## Stages

Each stage is one branch and one merge. Stage 1 blocks the rest; stages 2 and 3 can run in either
order once stage 1 is merged.

1. **Data (no UI). Done** in commit `caf982db` (`feat(opts-world-load, OPTS-128): expose the line, course
   and destination of each scheduled AI bus`). See "Stage 1 as built" below.
   Original scope: In `opts-world-load`: keep each scheduled bus's `ActiveSchedule` (line, title,
   stops) from the moment it is built. Extend the spawn request to carry it
   (`scheduled.rs:31-41`) and store it in `built` (`scheduled.rs:121`, called from
   `spawn/agent/route.rs:38`). Return the agent id with each pose for the maps (`state.rs:49`).
   Add a read-only accessor per bus with the next stop index. Pure types; no Bevy type in the new API;
   no new `bevy` dependency. Pure tests of the accessor and of the next-stop index.
2. **Mini map dots and arrows.** Add a filled-disc primitive next to `draw_ring`
   (`crates/opts-game/src/hud/minimap/raster/shapes.rs:33`). Draw a disc with a ground halo under the
   arrow of each scheduled bus (`raster/render.rs`, the route-vehicle loop at `:92`). Cull to the
   visible radius (`minimap/mod.rs:66`). Colour decided by the owner (Q6). The player's own bus is
   not drawn as a scheduled bus (`scheduled.rs:84`).
3. **Map menu dots and arrows.** The same drawing on the full-size map
   (`crates/opts-game/src/hud/fullmap/draw/render.rs:45`), with the bus list of
   `fullmap/draw/inputs.rs:61` carrying the agent id. Limit as the owner decides (Q7).
4. **Hover panel (map menu only). Done** in `8f7c9ebf` (see "Stage 4 as built").
   Original scope: Pick the nearest bus within a pixel radius of the cursor
   (`crates/opts-game/src/hud/fullmap/input.rs:23`; `viewport.rs:59` `screen_to_world`). Show a label
   in the pattern of `crates/opts-game/src/hud/control_label.rs:64`: line, destination, and the course
   (the stops with their scheduled times, next stop marked). Text as the map file gives it (Q9). The
   mini map has no hover.
5. **Performance and tests.** Apply the caps of the research document (section 4): the radius cull,
   at most 24 buses (the existing `MAX_SCHEDULED`, `scheduled.rs:28`), one pick pass per frame. Check
   the full-map redraw still meets its measured budget (`docs/src/architecture/minimap.md:120`, 3 to 4.4
   ms). Tests for the pick, the cull and the label text. Run the full test gate
   (`cargo test --workspace --no-fail-fast`).
6. **Docs.** Correct `docs/src/architecture/ai-traffic.md:265` (scheduled AI is implemented, not a
   later extension) and `docs/src/architecture/scheduled-traffic.md:63` (the new dots and the hover).

## Stage 2 as built (branch `agent/iss128-buses`)

- `ScheduledVehicles` (`hud/route_path/scheduled.rs`) keeps `buses` (the stage 1 records at the planner
  clock, `SessionEnvironment::seconds_of_day`) and `trains` apart; `poses` is unchanged for the full-size
  map and the control server (stage 3 moves the full-size map to `buses`).
- The mini map draws each scheduled bus within the visible radius as a dot in the route colour with a
  ground-coloured halo and the heading arrow inside (`raster/bus.rs`, `MapRoute::buses`). Trains stay
  plain arrows. The owner's Q4 (heading only), Q5 (dot size fixed in pixels, the cull is the visible
  radius) and Q6 (the existing route colour) are taken at their defaults; the owner has not confirmed them.
- Tests: `minimap/tests/buses.rs` (dot and arrow pixels, arrow direction, the radius cull and the heading
  of a bus).
- Not run by a test: the look of the dot and arrow at phone and desktop size, and the redraw budget
  (`minimap/config.rs:22`); both need a game run.

## Stage 3 as built (commit `846cea3f`)

- `fullmap/draw/buses.rs`: `bus_pixels` keeps the scheduled buses inside the square the canvas shows
  (half side = the view radius), with their heading. `with_buses` adds every scheduled bus to the list
  the redraw compares for motion.
- `fullmap/draw/render.rs`: trains go to `MapRoute.vehicles` (arrows), buses to `MapRoute.buses` (dots
  with the arrow inside, the mini map's primitive).
- `fullmap/draw/inputs.rs`: `route_overlay` takes the trains from `ScheduledVehicles.trains`; it read
  `poses`, which holds buses and trains.
- `fullmap/draw.rs`: the redraw follows bus motion. Before this stage only the markers were compared, so
  a map with only buses moving was redrawn at the 2 Hz idle rate.
- Q7 (how many buses on the full map) is not answered by the owner. Default taken: every scheduled bus
  in view, at most the 24 of `MAX_SCHEDULED`. The owner should confirm or name a limit.
- Tests: `fullmap/draw/tests/buses.rs` (5 tests: in-view cull with heading, square not circle, trains
  apart from buses, a bus in view drawn as a dot with the arrow inside through `draw_scene`, the redraw
  following a moving bus).
- Gate: `cargo test --workspace --no-fail-fast --all-features` 3541 passed, 2 failed, 8 ignored. The two
  failures are the known ones: `scenes::screens_match_their_goldens_at_1280x720` (opts-game) and
  `one_hundred_seeded_lane_changes_meet_the_gentleness_criteria` (opts-traffic `lane_change_statistics`;
  it still fails on this tree). `structure_audit`, `crate_graph` and `roadmap_audit` pass.
- Not run by a test: the look of the dots and arrows on the full-size map at the real screen size, and
  the full-map redraw cost with the buses (budget `minimap.md:120`). Both need a game run.

## Stage 4 as built (hover, map menu only; commit `8f7c9ebf`)

- `fullmap/hover.rs` (system `hover`, run after `overlay` in `fullmap/plugin.rs`): the scheduled bus
  under the cursor (within `PICK_RADIUS_PX` = 12 logical px of its dot, the nearest one) shows a label
  beside the cursor, a child of the overlay root. The label is removed when no bus is under the cursor
  or the map is shut. Unscheduled buses have no record and no hover (Q3 moot).
- `fullmap/hover/pick.rs`: `nearest_bus`, the pure hit test (`Viewport::world_to_screen` of each record).
- `fullmap/hover/text.rs`: `bus_label`, the text from the record: line, destination, then the whole course
  (Q8 default taken: every stop with its scheduled arrival, `HH:MM`, the next stop marked `>`; a stop
  without a map-file name shows `#<station id>`). Names as the map files give them (Q9, untranslated);
  only the three field names are localised (`hud-fullmap-bus-line`, `-destination`, `-course`, en and de).
- Q10 (per-bus delay) is not in the label: the record does not carry it.
- Tests: `fullmap/hover/tests.rs` (hit test: on a bus, away from every bus, nearest of two; label text:
  rows and next-stop mark, past the last stop, no course, an unnamed stop, a run past midnight; clock text).
- Gate: `cargo test --workspace --no-fail-fast --all-features` 3569 passed, 2 failed, 8 ignored. The failures:
  `scenes::screens_match_their_goldens_at_1280x720` (known) and `burst::a_burst_writes_n_frames_at_the_requested_interval`
  (frame spacing under machine load; it passes on rerun). `structure_audit`, `crate_graph`, `roadmap_audit`, clippy pass.
- Acceptance checks that need a game run: the look of the label (size, the panel, the text colour), the
  placement near the screen edges (the overlay root clips it), and a long course (many stops make the
  label tall; the root clips it at the bottom edge; Q8 may need a limit).

## Decisions and blockers (owner)

| # | Decision | Blocks |
| :--- | :--- | :--- |
| Q1 | Is "map menu" the full-size map (F6, M-0108)? | Stages 3 and 4 |
| Q2 | Are "AI buses" only the scheduled buses, or also unscheduled random traffic buses? | ~~Stage 1~~ **Decided 2026-11-30: scheduled only** (see "Owner decision") |
| Q3 | Unscheduled bus hover: nothing, the pool group name, or "no timetable"? | Moot: unscheduled buses get no hover (Q2 decision) |
| Q4 | Arrow: heading only, or also progress on the course? | Stage 2 |
| Q5 | Mini map dot radius: the visible zoom radius (100 to 1000 m) or a fixed radius? | Stage 2 |
| Q6 | Bus colour: keep the green route colour (as today), or a new colour for buses? | Stage 2 |
| Q7 | Full map: all scheduled buses in view, or only the nearest N? | Stage 3 |
| Q8 | Hover: the whole stop list with times, or only the next stops? | Stage 4 |
| Q9 | Timetable text shown as the map file gives it, untranslated? | Stage 4 |
| Q10 | Per-bus delay in the hover (not asked; needs the per-bus record)? | Stage 1, only if yes |

**Stage 1:** Q2 is decided (scheduled only, see above), so stage 1 is unblocked. Q10 was not asked
for and is not in stage 1; it stays open for stage 4.

## Stage 1 as built (commit `caf982db`)

- `ScheduledRequest` carries the run's `ActiveSchedule`; `ScheduledTraffic::record_bus` keeps it per bus
  while the vehicle is on the road (`built` calls it). Pruned with the vehicle (`free_gone_runs`).
- `ScheduledTraffic::buses(&poses, now) -> Vec<ScheduledBus>`: one record per scheduled vehicle among the
  poses. A record has `id: AgentId`, `run: RunRef`, `position: [f64; 2]`, `heading: f64`, `line`,
  `destination`, `course: Vec<ScheduledStop>` and `next_stop` (index of the stop the bus is at or heading
  to; `course.len()` when none is left). Unscheduled agents give no record.
- `TrafficState::agent_poses() -> Vec<(AgentId, [f64; 2], f64)>` supplies the ids with the poses.
- Tests: `crates/opts-world-load/tests/scheduled_buses.rs` (3 tests: a record with line, destination and
  course; no record for an unscheduled agent; next stop before, at, between and after the stops).
  The `opts-world-load` lib suite still passes (102).
- Known limits for stage 2: the test seam is `record_bus`, the same call `built` makes, so the spawn path
  itself is not run by a test. `now` is the clock of the caller; `next_stop` does not handle runs past
  midnight (times above 86,400 s), so stage 2 must pass the clock that matches them. Per-bus delay is not
  in the record (the run's `arrivals` are in `RunEntry`, not exposed; Q10).
- No new dependency and no new Bevy type in the API. `ScheduledBus` lives in
  `crates/opts-world-load/src/traffic/scheduled/bus.rs`.

## What stage 2 needs (from stage 1)

- Each frame or each redraw: `state.agent_poses()` then `sched.buses(&poses, now)` (`now` = the planner's
  clock, `env.seconds_of_day()`). The current scheduled list (`hud/route_path/scheduled.rs:27`, which uses
  `poses_where` and drops the id) can switch to this call.
- The owner's answers Q4 (arrow: heading only, or progress), Q5 (dot radius), Q6 (colour) and Q7 (limit on
  the full map) are still needed. Stage 2 can start with heading only and the visible-radius cull, which
  need no further answer.
- The player's own bus is not a scheduled bus, so it gets no record (`scheduled.rs:84`).

## Done when

Stage 1 (data):

- The schedule of each scheduled bus is kept from build until the bus is removed; a test builds a
  bus from a fixture timetable and reads its line, destination and stops back.
- The accessor returns the next stop index; a test covers before the first stop, at a stop, and
  after the last stop.
- No new `bevy` dependency in `opts-world-load` or `opts-traffic-schedule` (grep of both
  `Cargo.toml` files shows no new line); no new Bevy type in the new API (grep).
- No crate depends on a crate that depends on it (the cycle check of the crate graph holds).

Stage 2 (mini map):

- A scheduled bus within the visible radius is drawn as a disc with an arrow; a bus outside it is not.
- The player's own bus is not drawn as a scheduled bus.
- The disc primitive has a unit test (its pixels inside the radius, none outside).
- The mini map redraw stays within its budget (`minimap/config.rs:22`; the `hud.minimap` report).

Stage 3 (map menu):

- Each scheduled bus in view is drawn as a disc with an arrow on the full-size map.
- The limit the owner chose (Q7) is applied and tested.

Stage 4 (hover):

- Hovering a bus on the full-size map shows its line, destination and course; moving the cursor off
  it removes the label.
- Hovering an unscheduled bus shows what Q3 decides (a test covers that text).
- The mini map has no hover (no pick code there).

Stage 5 (performance and tests):

- The caps of research section 4 are in place and tested.
- The full-size map redraw is measured in a release build and recorded in `minimap.md` section 8.
- `cargo test --workspace --no-fail-fast` passes (not only the structure, clippy and doc gates).

Stage 6 (docs):

- `ai-traffic.md:265` no longer calls scheduled AI a later extension; `scheduled-traffic.md:63`
  describes the dots and the hover.

## Related

- Research: `docs/dev/research/ai-bus-map-2026-11-30.md`
- Mini map: `docs/src/architecture/minimap.md`; full-size map: its section 8
- Scheduled traffic: `docs/src/architecture/scheduled-traffic.md`
- Bevy rule: OPTS-063 and OPTS-127 (no new direct `bevy` declarations; facade rule)

## Decision brief (2026-12-31)

The stages built so far took defaults for most owner questions. The owner has not confirmed them (ticket, stages 2 and 3). Each default below is already in code; the decision is to confirm it or change it.

**Q1: Is "map menu" the full-size map (F6)?** Stages 3 and 4 treat it so. *Recommendation:* confirm yes. *If deferred:* no change; the build stays.

**Q4: Arrow shows heading only, or progress too?** Built: heading only. Options: (A) heading only; (B) heading plus progress, which needs the next-stop data. *Recommendation:* A. *If deferred:* A stays.

**Q5: Dot size fixed in pixels, or scaled with the visible radius?** Built: fixed pixels, cull at the visible radius. Options: (A) fixed; (B) scaled. *Recommendation:* A. Needs a look in the game. *If deferred:* A stays.

**Q6: Bus colour.** Built: the existing route green. Options: (A) keep; (B) a new colour. *Recommendation:* A; the owner checks in the game. *If deferred:* A stays.

**Q7: Full-map limit.** Built: every scheduled bus in view, at most 24 (`MAX_SCHEDULED`). Options: (A) the 24 cap; (B) nearest N, for example 12; (C) no cap. The redraw budget is 3 to 4.4 ms (ticket, `docs/src/architecture/minimap.md:120`). *Recommendation:* A. *If deferred:* A stays.

**Q8: How much of the course does the hover show?** Built: every stop with its time, next stop marked. Options: (A) whole course; (B) next N stops; (C) scrolling label. *Recommendation:* A, switching to B only if the in-game check shows long courses clipped at the bottom edge (ticket, stage 4). *If deferred:* A stays; long courses may clip.

**Q9: Timetable text untranslated?** Built: as the map file gives it; only field names are localised. Options: (A) keep; (B) translate stop names (needs a source). *Recommendation:* A. *If deferred:* A stays.

**Q10: Per-bus delay in the hover?** Not in the record; the run's arrivals are not exposed. Options: (A) no, for now; (B) yes, with new data plumbing. *Recommendation:* A; it can be added later without changing the other fields. *If deferred:* no delay shown.

**Q1 to Q10 status in the ticket:** Q2 is decided; Q3 is moot. The rest are open as the ticket lists them.

**Still open in the work (not a question):** stage 5 (release-build measurement and full test run) and the in-game visual check of dots and hover labels. The stage 3 run had two known test failures (ticket).

**Milestone:** none assigned (ticket line 25). Owner decides.

**Evidence read:** `OPTS-128` stages, owner decisions table (Q1 to Q10) and "What stage 2 needs". Code paths named by the ticket were not opened here (unverified).

**Owner needs:** one reply confirming or changing Q1 to Q10 defaults; a game run for the look and the redraw cost (stage 5); a milestone.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Yes, "map menu" is the full-size map (F6); see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Decision 2027-01-02: Heading only; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q5.** Decision 2027-01-02: Fixed pixel size; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q6.** Decision 2027-01-02: Keep the route green; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q7.** Decision 2027-01-02: Keep the cap of 24; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q8.** Decision 2027-01-02: Show the whole course; only the next N stops if long courses clip; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q9.** Decision 2027-01-02: Timetable text stays as the map file gives it; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q10.** Decision 2027-01-02: No delay in the hover for now; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Blocked (2027-01-02)

2027-01-02 swarm b06: blocked, stage 5 needs a release-build redraw measurement in the game, a full workspace test run and an in-game visual check. Checked: stages 1 to 4 and 6 are on `master`; `scheduled-traffic.md` describes the dots and the hover and `ai-traffic.md` section 8 calls scheduled AI implemented. Stage 5 remains: `minimap.md` section 8 has no redraw figure with the buses (needs the installation and a release-build game run), and `cargo test --workspace` was not allowed in this pass. The look of dots and label also needs a game run.
