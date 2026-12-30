# ISS-195: Spurhalteassistent (lane-keeping assist)

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | none assigned (owner intake, 2026-12-21) |
| **Status** | in progress: pure hint-only logic (`opts_sim::lane_assist::LaneAssist`, `LaneHint`), `threshold_from_lane_width` (from `[path]` field 4 width in `sli.md:195`), `I` action binding in `opts-bevy::action_keys::catalog`, `VehicleController` / `vehicle_input_system` wiring, Help table + EN/DE strings, and unit tests implemented 2026-12-29 per decision 0087; open: HUD display and acceptance criteria. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Area** | `opts-bevy` vehicle input and steering; road data in the map loader |

## Summary

Owner story (2026-12-21): "spurhalteassistent" (lane-keeping assistant). The bus steers to keep itself inside its lane while the assist is on.

## Open questions for the owner

1. **Where is the lane centre?** The paths already exist. OMSI map tiles place `[path]` splines (`.sli`) and junction paths (`.sco`); `crates/opts-traffic-lanes` builds them into a `LaneGraph`, which AI traffic follows and "Reset on road" uses (see `docs/src/architecture/ai-traffic.md`, section 3). Decide whether the assist steers to that path.
1a. **How wide is a lane?** Not established. The format docs read so far (`docs/src/formats/text/sli.md`, `sco.md`, `map/tiles.md`) give path geometry and `[rule]` entries, not a lane width. Find the width in the data or decide a value, before a lane-centre error can be measured.
2. How is it switched on and off, and which speed range does it work in?
3. Does steering input from the driver take over and switch it off, as in most lane-keeping systems?
4. Is it an assist only (it nudges back) or does it hold the lane?
5. Does it apply to the player bus only?

## Acceptance

Not yet testable. Once questions 1 and 1a are decided, write the criteria: lane-centre error on a straight road and on a curve, takeover by steering, and off state reproducing today's steering exactly.

## Research (2026-12-23)

Desk research note: [Driver assists research](../research/iss194-195-driver-assists-2026-12-23.md).

- Answered: a width **does** exist. A `[path]` record carries it (`sli.md:195`, `sco.md:439`; parsed at `crates/opts-omsi-scenery/src/formats/scenery/sli/parse/profile.rs:57`). It is copied into the lane graph but never read there (note section 2.2).
- Answered: the lane centre is the spline centre line offset by `offset_x` (`crates/opts-traffic/src/source/segments.rs:40`) (note section 2.3).
- Answered from public sources: German lanes are 2.75 m to 3.75 m wide; bus width limit 2.55 m (secondary sources; RASt 06 and StVZO § 32 text not read) (note section 5).
- Answered: AI traffic does not measure lateral offset; it sits on the centre line (note section 6.1). The player matcher picks a lane by distance, heading and course bonus (note section 6.2).
- Still open for the owner: activation speed and steering override. R79 and R130 texts could not be read here (note section 5.3).
- Still open, needs an OMSI install or a corpus check: whether the `[path]` width is the full lane width (note section 2.2).

## Research (2026-12-24)

Desk research note: [lane-keeping code and open questions](../research/iss195-2026-12-24.md). The `[path]` width is parsed and copied into lanes but traffic does not read it; no lane-keeping code exists.
