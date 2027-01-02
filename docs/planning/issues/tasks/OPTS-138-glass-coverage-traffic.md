---
id: OPTS-138
type: task
title: "Glass copies on traffic vehicles"
status: blocked
resolution: null
priority: low
severity: minor
milestone: M-0176
epic: null
blocked_by: []
relates_to: []
commits: [0b3392b6]
labels: []
created: 2026-12-04
updated: 2027-01-02
---

# OPTS-138: Glass copies on traffic vehicles

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-138 (Epic 2 of [M-0176](../../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | blocked: the traffic-bus check (Story 2.2) needs a game run and the owner's look |

## Goal

AI traffic vehicles load through the segment path with `None` for the glass store (`traffic/spawn/models.rs`).

## Story 2.1: pass the store to traffic

- [x] Add the glass store to the traffic spawn tuple (`traffic/spawn/params.rs`) and pass it at `traffic/spawn/models.rs` (no new top-level system parameter). Done: the store goes through `SpawnStores`, `spawn.rs`, `place.rs` (`finish_spawn`) and `models.rs` (`build_unit_models`), as `crate::stores::SegmentStores`; clippy clean; 112 world-load tests pass.
- [x] Check the names of glass parts on traffic vehicles against `is_glass_name`. Done (2026-12-04, file names in the installed OMSI 2 `Vehicles` folder, read-only): the matches are real windows (`Fenster*.tga`, `fenster.bmp`, `Glass*.dds`, `doorglas.dds`, `scheibenheizung.dds`, `Innenraum_Fahrerplatz_Glas*.tga`). One false match: `Dialogfenster_Warnung_*.dds` (a warning dialog, "dialog window"); it gets a copy only if its material blends, which is harmless on a flat display. Not yet checked: which of these are on traffic vehicles rather than the player's bus (the name list is for the whole install).

## Story 2.2: check traffic

- [ ] Visual check: a traffic bus 20 to 30 m in front, AO on and off, windows cropped (OPTS-140).

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss138-2026-12-24.md)

The glass store reaches traffic as the issue says; the traffic check at 20 to 30 m with a bus is still open, and OPTS-141 measured a van and a car at 10 to 15 m only.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Story 2.1 and 2.2 and the Research section (read).

Open questions: 2.

### Q1. Run the visual check of a traffic bus at 20 to 30 m, AO on and off, and who runs it?

- **(a) Agent runs it with the paired method used in OPTS-141 (same traffic, AO on and off).** Benefit: the OPTS-141 method already works for a van and a Civic. Cost: one game session with the install present. Risk: low.
- **(b) Owner runs it.** Benefit: the owner sees the result directly. Cost: owner time.
- **Recommendation: (a)**, then the owner look at the pair (OPTS-141). **If deferred:** the ticket stays open; OPTS-141's two passing pairs already cover cars and vans, not buses.
- **Owner needs to provide:** the game session, if the install is not on the agent machine.

### Q2. Which vehicles on the list of glass-named files are traffic vehicles, and which belong to the player's bus?

Story 2.1 says the name list is for the whole install and the traffic split is not yet checked.

- **(a) Agent checks by vehicle folder, read-only.** Benefit: closes the open note. Cost: small. Risk: none.
- **Recommendation: (a).** **If deferred:** the traffic check may pick a player-bus model by mistake.
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1 (the check itself); Q2 is a prerequisite for choosing the vehicle.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: An agent runs the paired check; the owner looks at the pair; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: An agent sorts the vehicles by folder, read-only; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

2027-01-02 swarm b07: blocked, Story 2.2 needs a game run with a traffic bus 20 to 30 m ahead, then the owner's look (decision 0099, OPTS-138 Q1); sorting the glass-named files by vehicle folder (Q2) needs the OMSI install
