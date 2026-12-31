---
id: ISS-145
type: epic
title: "Epic: editor builder tool for procedural generation, and an asset library"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0181
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-08
updated: 2026-12-27
---

# ISS-145: Epic: editor builder tool for procedural generation, and an asset library

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-145 |
| **Severity** | feature (proposed; no defect) |
| **Milestone** | [M-0181](../../../src/roadmap/phase-14/M-0181.md), Phase 14 (assigned 2026-12-08 by the project lead's request) |
| **Depends on** | [M-0051 Editor Mode](../../../src/roadmap/phase-6/M-0051.md) (Specified, not started): the editor must exist before a builder tool can live in it. Related: [M-0137](../../../src/roadmap/phase-14/M-0137.md) (in-game visual mesh editor, proposed) |
| **Status** | open: proposed 2026-12-08, blocked until the editor exists (M-0051); decision deferred: the editor is not started, so the generator specs wait for it; scope unchanged. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Request

The project lead asked for a builder tool inside the editor that generates map content procedurally, together with a library of the assets it places:

- **Houses**: procedural building generation.
- **Rails**: track layout, the rail lines of a map.
- **Pedestrian walkways**: footpaths along streets and around buildings.
- **Streets**: road layout and lanes.
- **Trees, shrubs and grass**: vegetation placement.
- **Asset library**: a reusable library of these assets (houses, track, path, road, plant pieces) that the builder places and that a user can extend.

## Scope and open questions

- The builder is an editor tool. It does not run in the game loop, so it is not a runtime system.
- Output format and storage: generated content must be written in the native model (`opts-model`, TOML), not as OMSI files. OMSI is read-only input ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)).
- Procedural rules (how a street, a house row or a rail curve is generated) need a specification before code, following the documentation-driven rule of [CONTRIBUTING.md](../../../../CONTRIBUTING.md). A spec under `docs/src/` comes first.
- Which crate owns it: a new L2 crate for generation rules (no Bevy), and editor UI in the editor crate. The layering rules of CONTRIBUTING.md apply.
- Asset library licence: every asset must be original or under a licence that allows redistribution; no OMSI assets are copied (ISS scope rule, CLAUDE.md section 8).

## Acceptance (to be refined when the editor exists; the full plan is in [M-0181](../../../src/roadmap/phase-14/M-0181.md))

1. A spec for each generator (houses, rail, walkway, street, vegetation) exists under `docs/src/`.
2. Each generator is deterministic for a seed.
3. The asset library has a documented format and at least one asset per category.
4. The builder places generated content in a map in the editor, and the result loads in the game.

## Research (2026-12-23)

Desk research note: [iss145-procedural-builder-2026-12-23](../../../dev/research/iss145-procedural-builder-2026-12-23.md).

- Native model (Q1): only objects and the project manifest exist. Splines, terrain, attachments, rules and light maps are not in `opts-model`; vegetation fits `NativeObject` now, streets and rails need the spline record first (section 2).
- Methods (Q2): OpenDRIVE spiral and cubic lane width for streets; CGA shape and split grammar for houses; Bridson Poisson-disk for vegetation; straight skeleton for roofs; WFC not needed for v1 (section 3). Rail numeric limits are not verified: the EBO §6 snippets conflict, and the official texts were not reachable (section 3.2).
- Determinism (Q3): the project already has SplitMix64 (`opts-traffic-density/src/rng.rs`). `rand` is transitive only, and its docs say `StdRng` and `SmallRng` are not portable. Proposed: reuse SplitMix64 with a golden test (section 4).
- Regeneration (Q4): UUID v7 for new splines (decision 0063) is time-ordered, so a rerun would mint new IDs. Proposed: stable keyed IDs for generated elements plus an override layer. Houdini's docs were not retrieved (section 5).
- Assets (Q5): Poly Haven, ambientCG and Kenney state CC0 on their pages (snippets); OSM data is ODbL. Whether OSM-derived roads are an adapted database is a legal question for the owner (section 6).
- Still open for the owner: the native spline segment layout, the mesh format, terrain height, and the ID rule for generated splines. Proposed generator order: vegetation, houses, streets, walkways, rails (section 7).
