---
id: ISS-054
type: task
title: "Roaming emergency and service vehicles depend on the map's global.cfg"
status: backlog
resolution: null
priority: low
severity: minor
milestone: M-0173
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-11-22
updated: 2026-12-27
---

# ISS-054: Roaming emergency and service vehicles depend on the map's global.cfg

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-054. Owner request 2026-11-22 (new feature; not a research item) |
| **Severity** | minor (provisional; the groups already spawn, so the gap is the setting and the siren rule) |
| **Milestone** | [M-0173](../../../src/roadmap/phase-18/M-0173.md) Roaming Emergency and Service Vehicles (global.cfg) (proposed 2026-11-22); collision response with police and ambulance in [M-0171](../../../src/roadmap/phase-18/M-0171.md) |
| **Status** | decided 2026-12-27 by the agent (decision 0084): roaming services use the map's group lists and density, no switch in global.cfg (format page addendum); siren priority stays in M-0049 Phase E. Open: one-map game check; service kind of the group `Emergency` (owner). |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

The owner asks for emergency and other roaming services (police, ambulance and similar) that are active on the road. Their presence should depend on the map's `global.cfg` roaming setting.

- The map format page ([global.cfg](../../../src/formats/map/global-cfg.md)) lists the traffic curves `[trafficdensity_road]` and `[trafficdensity_passenger]`. It lists no roaming or service key. The setting the owner describes is not documented there today.
- The groups themselves are in the map's AI lists: `ailists.cfg` defines each group, and `unsched_vehgroups.txt` names the unscheduled ones. The lists page shows `Ambulance` and `Emergency` as group names ([lists](../../../src/formats/map/lists.md), `[aigroup_2]`).
- The AI traffic page says that every group a map lists now drives, including `Polizei`, `RTW` and `Feuerwehr` (2026-10-26, [ai-traffic](../../../src/architecture/ai-traffic.md), line 217). An earlier census said that only `NormalCars` was used ([ai-vehicle-config](../../../src/meta/ai-vehicle-config-2026-10-14.md), line 135); that is superseded by the 2026-10-26 change.
- Emergency vehicles read `TrafficPriority` and `TrafficPriorityWarningNeeded` for their siren logic ([ai-traffic](../../../src/architecture/ai-traffic.md), line 56). M-0049 still lists "`TrafficPriority` for emergency vehicles" as open.

So the groups already spawn. What is missing is the map-level setting (its source is not yet established), the siren priority, and a check of the behaviour near the player.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). The format is described from OPTS's own parser and the public format pages only. Scripts may be read in prose for logic and variable names. No OMSI script text or sound text is copied into the repository or into this file.

## Work

1. Read [global.cfg](../../../src/formats/map/global-cfg.md) and [lists](../../../src/formats/map/lists.md) again. If a roaming or service key exists in the corpus, document it as a format fact with its counts. If none exists, record that the setting the owner describes is not in the format, and name the file that carries the group instead.
2. Confirm on one map that the emergency groups spawn and drive, and record which ones.
3. Decide the siren priority with M-0049 and M-0111: either here, or in M-0111 with a reason.
4. Check the density of these groups against the map's traffic curve, as for the other AI groups.

## Done when

- The format page states, in prose, whether `global.cfg` controls roaming or service vehicles, and which file does if not.
- One map is checked, and the result is recorded in M-0173.
- The siren priority is decided, with the milestone that holds it.

## Research (2026-12-23)

Research note: [collisions, emergency vehicles and passenger thresholds (ISS-044, ISS-054)](../../../dev/research/iss044-054-collisions-emergency-2026-12-23.md).

- Answered: `global.cfg` has no roaming or service key. The parser accepts 20 keywords and none is one of them; the groups come from `ailists.cfg`, `unsched_vehgroups.txt` and `unsched_trafficdens.txt` (section 2.1).
- Answered: groups spawn through the pool in `crates/opts-world-load/src/traffic_variant/groups.rs:54`; density applies (group factor times curve, or the road curve), and emergency groups use the same path (section 2.2).
- Answered: `TrafficPriority` and `TrafficPriorityWarningNeeded` are not read or written by any system; they are zero-fed input rows (`crates/opts-sim/src/script/inputs/table/cab.rs:49`). The siren item is open in M-0049 Phase E (`docs/src/roadmap/phase-4/M-0049.md:67`), not in M-0111 (section 2.4).
- Answered from public sources (German Wikipedia, StVO text not reached): §11(2) free lane, §38 clear the way, §35 special rights; a proposed AI priority rule is in section 3.
- Open: whether one map spawns and drives the emergency groups (needs the game and OMSI), and the StVO texts from gesetze-im-internet.de (host did not resolve here).
