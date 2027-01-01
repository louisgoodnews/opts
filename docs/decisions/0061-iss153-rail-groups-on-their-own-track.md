# 0061: OPTS-153: a rail AI vehicle runs only on the track of its own group

- **Status:** decided
- **Date:** 2026-12-09
- **Decided by:** owner (relayed by the coordinator)
- **Scope:** OPTS-153 (Wuppertal2: the Schwebebahn spawned on ordinary railroads); no milestone assigned
- **Supersedes:** none
- **ADR:** none

## Context

Rail AI spawning picked one random rail lane and one random rail spec, with no check between them. On Wuppertal2 the suspension railway (`SCH_front`) therefore appeared on ordinary railroads.

Three options were on the table (OPTS-153, Story 2):

- (a) apply the path `[rule]` flags to rail lanes. The data has no such rule: no spline-owned `[rule]` lies on a rail path, and every `trafficdensity` flag on Wuppertal2 is `0`.
- (b) restrict each rail spec to the lanes of its own group's track.
- (c) leave the spawner as it is.

The data behind (b), measured on Wuppertal2 (OPTS-153 notes and [scheduled traffic](../src/architecture/scheduled-traffic.md#which-track-each-rail-group-uses-wuppertal2-iss-153)):

- The tour `SchwebebahnKI` (its trips `60_Vohwinkel` and `60_Oberbarmen`) has 721 track entries. All of them are splines of the profile `WUP_Schiene.sli`.
- The ordinary groups `ICE3`, `Doppelstock`, `NWB Talent Doppelt` and `X-Wagen S6` use only `rail_wood_S49.sli`.
- `Kaiserwagen` uses the suspension track.

The spawner also dropped the other rail groups whenever a depot rail vehicle existed. On Wuppertal2 that left the suspension railway as the only unscheduled rail spec.

## Options

- **(a)** Rejected: there is no rule to apply.
- **(b)** Chosen. A spec may take a lane only if the lane's source element (the spline or object identifier code it was built from) is among the track elements of its group's scheduled trips. A group without scheduled track data keeps no restriction.
- **(c)** Rejected: it keeps the wrong placement the owner reported.

## Decision

1. A rail AI spec of a group that has scheduled trips on this map (`.ttr` track entries) takes only lanes whose source element is in those entries. A group with no such data is not restricted.
2. The "named fleet" filter counts a group as the map's own when it is a depot group, a tram group, or a group with scheduled track data on the map. Other groups are used only when the map names no fleet.
3. The rule is applied at the spawn point: a random lane is drawn first, then one spec is chosen among those that fit the lane. A lane that fits no spec is skipped for that attempt.

## Not verified (open)

Whether OMSI keeps **unscheduled** rail AI to the track of its group. No file of Wuppertal2 states it, and the `unsched_*` files are absent. The rule above rests on the scheduled trips only. The owner should check it in-game or against documentation before the rule is extended to other rules of the spawner.

Groups without scheduled data (on Wuppertal2 `Kohle` and `KesselGueter`) keep no restriction under point 1. Under point 2 they are not named, so they are dropped while the map names a fleet; this is the existing rule and is not changed here.

## Consequences

- The Schwebebahn spawns only on the suspension track of Wuppertal2 (test: `schwebebahn_spec_is_never_placed_on_an_ordinary_rail_lane`).
- The other rail groups of Wuppertal2 (`ICE3`, `Doppelstock`, `NWB Talent Doppelt`, `X-Wagen S6`, `Kaiserwagen`) become spawn candidates. They spawn only on their own track.
- On other maps the named-fleet filter also keeps groups whose timetable trips run on the map. This can add traffic where the map's timetables name regional or metro groups. Not measured yet.
- `FootLane` carries the source identifier code (`source`).
