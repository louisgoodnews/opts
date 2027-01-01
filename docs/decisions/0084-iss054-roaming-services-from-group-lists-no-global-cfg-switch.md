# 0084: OPTS-054: roaming emergency and service vehicles follow the map's group lists and density, with no switch in global.cfg; the siren priority stays in M-0049

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-054](../planning/issues/tasks/OPTS-054-roaming-emergency-services.md); [M-0173](../src/roadmap/phase-18/M-0173.md); [M-0049](../src/roadmap/phase-4/M-0049.md) (siren priority, Phase E); [global.cfg](../src/formats/map/global-cfg.md)

## Context
The owner asked for emergency and service vehicles that are active on the road, depending on a `global.cfg` setting. The format has no such key: the parser accepts 20 keywords and none of them is a roaming or service key (research note 2026-12-23). The groups already spawn from `ailists.cfg` and `unsched_vehgroups.txt` through the density rules (`crates/opts-world-load/src/traffic_variant/groups.rs:54`). `TrafficPriority` and `TrafficPriorityWarningNeeded` are not read by any system; the siren item is open in M-0049 Phase E. The code already dispatches the responders of `Polizei`, `RTW` and `Feuerwehr` to incidents (`crates/opts-world-load/src/traffic/response.rs`); the group `Emergency` has no service kind yet, with a TODO for the owner.

## Options
- **A.** Use the existing group lists and the map's density; no new field. Low cost.
- **B.** A project switch with its own key in the map files. Departs from the format.
- **C.** An invented switch in `global.cfg`. Contradicts the format.

## Decision
Option A. The roaming services come from the groups in the map's lists and follow its traffic density. No switch is added to `global.cfg`. The siren priority rule stays in M-0049 Phase E, where the open item already is, and is not handed to M-0111.

## Consequences
- The format page [global.cfg](../src/formats/map/global-cfg.md) records in prose that `global.cfg` has no roaming or service key, and names the files that do (`ailists.cfg`, `unsched_vehgroups.txt`, `unsched_trafficdens.txt`).
- The `Emergency` group still has no service kind and roams without responding. Naming it is an owner question (the TODO in `kind.rs`); it is not decided here.
- One map must still be checked in the game to see that the emergency groups spawn and drive. That is open.
- The siren priority is built in M-0049 Phase E. A change there does not need a new record.
