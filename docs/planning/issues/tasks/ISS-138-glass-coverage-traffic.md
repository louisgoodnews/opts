---
id: ISS-138
type: task
title: "Glass copies on traffic vehicles"
status: in-progress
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
updated: 2026-12-25
---

# ISS-138: Glass copies on traffic vehicles

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-138 (Epic 2 of [M-0176](../../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | in progress: glass store reaches AI traffic (`0b3392b6`); visual check with a bus at 20 to 30 m open (story 2.2) |

## Goal

AI traffic vehicles load through the segment path with `None` for the glass store (`traffic/spawn/models.rs`).

## Story 2.1: pass the store to traffic

- [x] Add the glass store to the traffic spawn tuple (`traffic/spawn/params.rs`) and pass it at `traffic/spawn/models.rs` (no new top-level system parameter). Done: the store goes through `SpawnStores`, `spawn.rs`, `place.rs` (`finish_spawn`) and `models.rs` (`build_unit_models`), as `crate::stores::SegmentStores`; clippy clean; 112 world-load tests pass.
- [x] Check the names of glass parts on traffic vehicles against `is_glass_name`. Done (2026-12-04, file names in the installed OMSI 2 `Vehicles` folder, read-only): the matches are real windows (`Fenster*.tga`, `fenster.bmp`, `Glass*.dds`, `doorglas.dds`, `scheibenheizung.dds`, `Innenraum_Fahrerplatz_Glas*.tga`). One false match: `Dialogfenster_Warnung_*.dds` (a warning dialog, "dialog window"); it gets a copy only if its material blends, which is harmless on a flat display. Not yet checked: which of these are on traffic vehicles rather than the player's bus (the name list is for the whole install).

## Story 2.2: check traffic

- [ ] Visual check: a traffic bus 20 to 30 m in front, AO on and off, windows cropped (ISS-140).

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss138-2026-12-24.md)

The glass store reaches traffic as the issue says; the traffic check at 20 to 30 m with a bus is still open, and ISS-141 measured a van and a car at 10 to 15 m only.
