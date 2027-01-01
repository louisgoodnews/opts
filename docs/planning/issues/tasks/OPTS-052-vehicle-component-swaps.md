---
id: OPTS-052
type: task
title: "Vehicle component swaps (displays, on-board computer, ticket printer)"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0169
epic: null
blocked_by: []
relates_to: [OPTS-053]
commits: [689d801f, 880b70de]
labels: []
created: 2026-11-22
updated: 2026-12-31
---

# OPTS-052: Vehicle component swaps (displays, on-board computer, ticket printer)

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-052. Research item RG-11 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | [M-0169](../../../src/roadmap/phase-18/M-0169.md) Vehicle Component Swaps (proposed 2026-11-22), kept separate from [M-0135](../../../src/roadmap/phase-14/M-0135.md), which is not extended |
| **Status** | done (2026-12-29): M-0135 scope note, M-0169 status line (approved 2026-11-25, decision 0083), and ticket-printer compatibility link against `M-0156` (`GivenTicket`/`GiveChangeCoin`) and `OPTS-053`/`M-0170` (decision 0035) are all recorded. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

LOTUS lists swappable vehicle modules for displays, on-board computers and ticket printers. OPTS has a vehicle profile override planned in M-0135. That design covers sound, script, constant and mesh swaps for a vehicle, with a patch layer over the base OMSI vehicle ([M-0135](../../../src/roadmap/phase-14/M-0135.md)).

M-0135 does not mention displays, on-board computers or ticket printer modules. A search of the milestone for those terms gives no hit. The swap of a display or printer is a different unit from a mesh or script swap, because it changes which scripts and triggers run.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). The swap rules are OPTS's own. LOTUS's module pack and its data are not used.

## Work

1. Decide whether component swaps go into M-0135's scope. If yes, add them to the override schema and state how a swapped module names its scripts and triggers.
2. If no, open a new proposed item and link it from M-0135.
3. Check the ticket-printer part against the fare and ticket work in [M-0156](../../../src/roadmap/phase-16/M-0156.md) and [OPTS-053](OPTS-053-stop-dependent-fares.md), so that a printer swap does not fork the ticket model.

## Done when

- M-0135 has a scope note that says whether component swaps are in its scope, or a new proposed item exists and is linked.

## Research (2026-12-24)

See the [research note](../../../dev/research/iss052-2026-12-24.md). The M-0135 scope note of 2026-11-25 meets the Done-when item; M-0169 still says "not approved to start", which conflicts with it.
