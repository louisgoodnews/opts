# ISS-153: Rail vehicles drive on the normal railroads, not on their own track

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage) |
| **Status** | open, 2026-12-09; found in the Wuppertal2 map with the owner's screenshot; no fix yet |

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

## Stories

- [ ] Story 1: find which rail paths belong to the suspension track on Wuppertal2, and which `[rule]` or group marks them. Record the finding in prose with file and line references (ADR-0002: no script text in the repository). Verified by: a note in this issue.
- [ ] Story 2: decide how the rail spawner chooses lanes per spec. Options: (a) apply the path `[rule]` flags to rail lanes when spawning; (b) restrict each rail spec to the lanes of its own group. Verified by: a decision in `docs/decisions/`.
- [ ] Story 3: implement the decision in `crates/opts-world-load/src/rail/ai/spawn.rs` (and the lane data it needs), with a test that a Schwebebahn spec is never placed on an ordinary railroad lane of the same map. Verified by: the test fails on the parent commit and passes on the fix (BOARD DoD 10).
- [ ] Story 4: check the other maps with rail AI specs (the same pattern may appear elsewhere). Verified by: a list in this issue.

## Out of scope

- The Schwebebahn's own physics and sound.
- The rail signalling of scheduled trains.
