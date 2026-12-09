# ISS-153: Rail vehicles drive on the normal railroads, not on their own track

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage) |
| **Status** | open, 2026-12-09; found in the Wuppertal2 map with the owner's screenshot; Story 1 answered (scheduled trips); Story 2 decided by the owner ([decision 0061](../../decisions/0061-iss153-rail-groups-on-their-own-track.md)); Story 3 committed as `d01e6ade` (fix in code, hook passed); log run of unscheduled AI pending |

## Problem

On the Wuppertal2 map the Schwebebahn (`SCH_front`, the suspension railway) is spawned as an AI rail vehicle on the ordinary railroad lanes of the map. In the owner's screenshot (2026-12-09, in the drive, from the bus at the Lenneper Strasse stop) the suspension-railway trains run on the standard tracks next to the road, where the map has no suspension track.

## Evidence (2026-12-09)

- `ailists.cfg` of Wuppertal2 puts the Schwebebahn in its own depot group, `SchwebebahnKI` (depot `Wuppertal`), with the vehicle `Vehicles\WUP_Schwebebahn\SCH_front.ovh` and fleet numbers 1 to 31. It is not in the unscheduled `NormalCars` group, which lists road cars only.
- The map's tiles place the suspension track as spline attachments of the `WUP_SchwebebahnKI` models. The group name occurs in two tiles only (`tile_1286_10894.map`, `tile_1314_10907.map`). No lane is tagged with the group name.
- The log line `AI rail/cycle vehicle spawned {vehicle=SCH_front, units=3, lane=3}` and `lane=27` (session of 2026-12-09) shows the spawn on ordinary rail lanes.

## Where the code is

- `crates/opts-world-load/src/rail/ai/spawn.rs`, `try_spawn`: one random spot on the rail network (`net.random_spot`), then one random spec from the whole pool of rail specs. The spec's traffic group is never checked against the lane, so a Schwebebahn spec can be placed on any rail lane.
- `crates/opts-world-load/src/rail/ai/` builds the pool of rail specs and the rail network; the lanes carry no group.
- `docs/src/architecture/ai-traffic.md` describes the `[rule]` entries per path that restrict vehicle types (`bus`, `trucks`, `no_cars`). These rules are applied to road lanes. The rail spawner does not apply them.

## Findings (2026-12-09, session on `agent/iss153-rail-trains`)

Method: a scan of the Wuppertal2 `TTData`/`Chrono` timetables and tile files (scratch only, no game code, no script text kept). The write-up is in [scheduled-traffic.md](../../src/architecture/scheduled-traffic.md#which-track-each-rail-group-uses-wuppertal2-iss-153).

- **Which track is the suspension track.** The `.sli` profile `Splines\ADDON_Wuppertal\WUP_Schiene.sli` is the Schwebebahn's track: all 721 track entries of its two scheduled trips (`TTData\60_Vohwinkel.ttr`, `TTData\60_Oberbarmen.ttr`) are `WUP_Schiene` splines. The vehicle group is `SchwebebahnKI` (`[newtour]` line 2, `TTData\60 Schwebebahn.ttl`). The other rail profiles on the map (`Ruede\rail_wood_S49.sli`, 631 records, and `rail_concrete_01.sli`, 16) carry no entry of any Schwebebahn trip. The group `Kaiserwagen` uses the same track; the ordinary groups `ICE3`, `Doppelstock`, `NWB Talent Doppelt`, `X-Wagen S6` use only `rail_wood_S49`.
- **Rules.** No spline-owned `[rule]` lies on a rail path, and every `trafficdensity` flag is `0`. Option (a) below has nothing to apply to.
- **Path type.** The suspension track's `[path]` has type `2`, the same as an ordinary track. The type does not identify the surface.
- **Spawn pool, read from the code (not run).** Before `d01e6ade`, `load_rail_variants` kept depot vehicles (`own`) and dropped the other rail groups when any depot rail vehicle existed (`any_own`), which hid the `ICE3` and other `[aigroup_2]` trains. `d01e6ade` counts groups with scheduled track data as the map's fleet. Whether the spawn now shows them is not yet confirmed by a log run.
- **Lanes carried no profile before `d01e6ade`.** `FootLane` (`crates/opts-sim-pedestrian/src/pedestrian/lane/model.rs`) had no source id, so the spawner could not tell a Schwebebahn lane from a railroad lane. It now carries `source` (spline or object id code), and `try_spawn` places a rail spec only where `fitting_specs` allows it.

## Stories

- [x] Story 1: the suspension track and its group are identified (see Findings). Not answered: whether OMSI keeps **unscheduled** rail AI to its group's track. No file of Wuppertal2 states it, and the `unsched_*` files are absent. The scheduled trips are the only evidence. Verified by: the note above and the write-up in `scheduled-traffic.md`.
- [x] Story 2 (decision 0061, 2026-12-09, owner: yes): each rail spec takes only lanes of its own group's scheduled track; the named-fleet filter counts groups with track data. Option (a) is ruled out by the data (no rail rules). The owner's decision covers scheduled trips; that unscheduled rail AI follows its group's track is not verified. Verified by: [decision 0061](../../decisions/0061-iss153-rail-groups-on-their-own-track.md).
- [~] Story 3 (committed as `d01e6ade`, pre-commit hook EXIT 0; the test `schwebebahn_spec_is_never_placed_on_an_ordinary_rail_lane` is in `tracks.rs`; on the parent commit it does not compile, because the function it tests does not exist yet, so the failure is a missing symbol, not an assertion; the full test gate is recorded in the commit follow-up): implement the decision in `crates/opts-world-load/src/rail/ai/spawn.rs` (and the lane data it needs), with a test that a Schwebebahn spec is never placed on an ordinary railroad lane of the same map. Verified by: the test fails on the parent commit and passes on the fix (BOARD DoD 10).
- [ ] Story 4: check the other maps with rail AI specs (the same pattern may appear elsewhere). Verified by: a list in this issue.

## Out of scope

- The Schwebebahn's own physics and sound.
- The rail signalling of scheduled trains.
