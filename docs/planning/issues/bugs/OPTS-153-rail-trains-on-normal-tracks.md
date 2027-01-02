---
id: OPTS-153
type: bug
title: "Rail vehicles drive on the normal railroads, not on their own track"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [e5641ea5, b2890743]
labels: []
created: 2026-12-09
updated: 2027-01-02
---

# OPTS-153: Rail vehicles drive on the normal railroads, not on their own track

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage) |
| **Status** | blocked: the Wuppertal2 game check and the unscheduled-spawn log need a game run. |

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

Method: a scan of the Wuppertal2 `TTData`/`Chrono` timetables and tile files (scratch only, no game code, no script text kept). The write-up is in [scheduled-traffic.md](../../../src/architecture/scheduled-traffic.md#which-track-each-rail-group-uses-wuppertal2-iss-153).

- **Which track is the suspension track.** The `.sli` profile `Splines\ADDON_Wuppertal\WUP_Schiene.sli` is the Schwebebahn's track: all 721 track entries of its two scheduled trips (`TTData\60_Vohwinkel.ttr`, `TTData\60_Oberbarmen.ttr`) are `WUP_Schiene` splines. The vehicle group is `SchwebebahnKI` (`[newtour]` line 2, `TTData\60 Schwebebahn.ttl`). The other rail profiles on the map (`Ruede\rail_wood_S49.sli`, 631 records, and `rail_concrete_01.sli`, 16) carry no entry of any Schwebebahn trip. The group `Kaiserwagen` uses the same track; the ordinary groups `ICE3`, `Doppelstock`, `NWB Talent Doppelt`, `X-Wagen S6` use only `rail_wood_S49`.
- **Rules.** No spline-owned `[rule]` lies on a rail path, and every `trafficdensity` flag is `0`. Option (a) below has nothing to apply to.
- **Path type.** The suspension track's `[path]` has type `2`, the same as an ordinary track. The type does not identify the surface.
- **Spawn pool, read from the code (not run).** Before `d01e6ade`, `load_rail_variants` kept depot vehicles (`own`) and dropped the other rail groups when any depot rail vehicle existed (`any_own`), which hid the `ICE3` and other `[aigroup_2]` trains. `d01e6ade` counts groups with scheduled track data as the map's fleet. Whether the spawn now shows them is not yet confirmed by a log run.
- **Lanes carried no profile before `d01e6ade`.** `FootLane` (`crates/opts-sim-pedestrian/src/pedestrian/lane/model.rs`) had no source id, so the spawner could not tell a Schwebebahn lane from a railroad lane. It now carries `source` (spline or object id code), and `try_spawn` places a rail spec only where `fitting_specs` allows it.

## Stories

- [x] Story 1: the suspension track and its group are identified (see Findings). Not answered: whether OMSI keeps **unscheduled** rail AI to its group's track. No file of Wuppertal2 states it, and the `unsched_*` files are absent. The scheduled trips are the only evidence. Verified by: the note above and the write-up in `scheduled-traffic.md`.
- [x] Story 2 (decision 0061, 2026-12-09, owner: yes): each rail spec takes only lanes of its own group's scheduled track; on Wuppertal2 only, the named-fleet filter counts groups with track data (other maps unchanged; see the per-map check below). Option (a) is ruled out by the data (no rail rules). The owner's decision covers scheduled trips; that unscheduled rail AI follows its group's track is not verified. Verified by: [decision 0061](../../../decisions/0061-iss153-rail-groups-on-their-own-track.md).
- [~] Story 3 (committed as `d01e6ade`, pre-commit hook EXIT 0; the test `schwebebahn_spec_is_never_placed_on_an_ordinary_rail_lane` is in `tracks.rs`; on the parent commit it does not compile, because the function it tests does not exist yet, so the failure is a missing symbol, not an assertion; the full test gate is recorded in the commit follow-up): implement the decision in `crates/opts-world-load/src/rail/ai/spawn.rs` (and the lane data it needs), with a test that a Schwebebahn spec is never placed on an ordinary railroad lane of the same map. Verified by: the test fails on the parent commit and passes on the fix (BOARD DoD 10).
- [x] Story 4: check the other maps with rail AI specs (the same pattern may appear elsewhere). Verified by: a list in this issue.

## Scope and per-map check (owner decision, 2026-12-09)

The owner narrowed the change: only Wuppertal2 gets the new rule (a group with scheduled track data
counts as the map's fleet, which restores the other rail groups there). Every other map keeps the
parent's spawned set. The gate is the map folder name (`name_fleet` in
`crates/opts-world-load/src/rail/ai/variants.rs`, `WorldLoadJob::map_folder_name`). A data rule was
tried first: "own depot fleet has track data" is true on five other maps as well, so it did not select
Wuppertal2 alone. The track restriction on placement applies to every map with track data; it does
not change the spawned set.

Check: `opts-scratch/work/iss153-rail/compare_parent_rule.py` (scratch, not committed) computes, per
map, the rail specs kept by the parent rule and by the new rule from the same AI lists and timetables.
Rail = `[type] 2` vehicle file with mass at least 1 t, or a `.zug` train file. Light vehicles are not
trains. Result: 41 maps with rail specs; 40 identical; only Wuppertal2 differs.

| Map | Parent kept rail specs | New rule kept | Difference |
| :--- | ---: | ---: | :--- |
| Aachen Linie 33 | 1 | 1 | none |
| Ahlheim 5 | 12 | 12 | none |
| Ahlheim_Laurenzbach Updated | 1 | 1 | none |
| BRT Berlin | 21 | 21 | none |
| Bad_Huegelsdorf_2020 | 5 | 5 | none |
| Berlin-Spandau | 29 | 29 | none |
| DBC_Map | 14 | 14 | none |
| Dusseldorf | 10 | 10 | none |
| Gladbeck | 2 | 2 | none |
| Grundorf | 1 | 1 | none |
| HB_2017_Bremen-Nord_FIKTIV | 2 | 2 | none |
| HB_2026_Bremen-Nord | 2 | 2 | none |
| HB_76_Bremen-Nord | 2 | 2 | none |
| HafenCityHamburg | 8 | 8 | none |
| Hamburg109 | 6 | 6 | none |
| Hamburg109_2 | 6 | 6 | none |
| HamburgLi20 | 8 | 8 | none |
| Hohenkirchen - Herrenhof | 2 | 2 | none |
| Koeln | 2 | 2 | none |
| Lemmental_Neuenbreid | 11 | 11 | none |
| Lucerne_Line_24_ | 1 | 1 | none |
| Muenchen | 5 | 5 | none |
| Oberstedt_2017 | 2 | 2 | none |
| Palma | 6 | 6 | none |
| Rheinhausen | 1 | 1 | none |
| Ruhrau V2 | 6 | 6 | none |
| Ruhrgebiet | 2 | 2 | none |
| St-Servan | 3 | 3 | none |
| Städtedreieck21 V2 | 2 | 2 | none |
| TH_Wald | 10 | 10 | none |
| Tram | 2 | 2 | none |
| Vienna_2005_Line_24A | 4 | 4 | none |
| Waldhofen | 2 | 2 | none |
| Wien_1_2005_Linie_24A | 4 | 4 | none |
| Wien_1_2006_Linie_24A | 4 | 4 | none |
| Wien_2_2005_Linie_23A | 6 | 6 | none |
| Wien_2_2006_Linie_23A | 6 | 6 | none |
| Winsenburg | 5 | 5 | none |
| Wuppertal2 | 1 | 6 | +5 (Wuppertal2 only, see below) |
| Wuppertal_639 | 1 | 1 | none |
| X10 Berlin | 15 | 15 | none |

Wuppertal2 under the new rule: `SchwebebahnKI`, `X-Wagen S6`, `NWB Talent Doppelt`, `Doppelstock`,
`ICE3`, `Kaiserwagen` are spawned; `Kohle` and `KesselGueter` (no track data) are not spawned, as in
the parent. Limit of this check: the Python scan mirrors the Rust rule, it does not run the game.

## Out of scope

- The Schwebebahn's own physics and sound.
- The rail signalling of scheduled trains.

## Decision brief (2026-12-31)

Decision 0061 (owner yes, 2026-12-09) is in. Open: the test's parent-commit evidence and the unscheduled rail AI question.

### Q1. Is a compile failure on the parent commit acceptable evidence for the placement test?

- The ticket says the test `schwebebahn_spec_is_never_placed_on_an_ordinary_rail_lane` does not compile on the parent commit (a missing function), so the failure is a missing symbol, not an assertion (Story 3).
- **Options**
  - A. Accept it and record the reason in the commit body. Benefit: no rework. Cost: BOARD DoD 10 asks for a failing assertion. Risk: a weak regression signal.
  - B. Rewrite the test to fail on an assertion on the parent commit (for example by calling the old spawn path). Cost: a small test change. Risk: none.
- **Recommendation: B.** DoD 10 asks for it.
- **Owner provides:** a choice, or accept A explicitly.

### Q2. Does unscheduled rail AI also keep to its group's track?

- The decision covers scheduled trips only; the ticket says no file states the unscheduled case (`unsched_*` files absent).
- **Options:** A. Accept the scheduled-only scope (current). B. Check one game log for an unscheduled Schwebebahn spawn. C. Extend the rule to unscheduled rail AI now.
- **Recommendation: B, then A.** C would change behaviour without evidence.
- **If the owner defers:** the fix stands for scheduled trips; the unscheduled case stays unverified.

### Q3. Wuppertal2 game check

- Needed: one log or screenshot in Wuppertal2 with no Schwebebahn on the ordinary tracks.
- **Owner provides:** the game run, and the choice in Q2.

**Index hand-off:** Q1 (test evidence) and the Wuppertal2 game check.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Rewrite the test so that it fails on an assertion on the parent commit; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Check one game log for an unscheduled spawn; until then the rule covers scheduled trips only; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Check Wuppertal2 in the game; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the Wuppertal2 game check and the unscheduled-spawn log need a game run. Checked on `origin/master`: `e5641ea5` and `b2890743` are there; the placement test is in `crates/opts-world-load/src/rail/ai/tracks/tests/unit.rs`. Code work still open (decision 0099 Q1): rewrite that test so that it fails on an assertion on the parent commit. Decision 0099 Q2 and Q3 need the game.
