# 0072: OPTS-144: scenery light maps on window glass follow their variable

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the project owner, who chose option 2 of the OPTS-144 finding
- **Scope:** OPTS-144 (Story 4.1), milestone M-0176
- **Supersedes:** none

## Context

OPTS-140 said that scenery parts with light maps keep the standard material. The code did not do that: `glass_copy_of` excludes alpha, free-texture and rendered-text parts only, so a light-mapped scenery glass pane got a glass copy whose light was never driven (`scenery_runtime/effects.rs` queried `StandardMaterial` only).

## Decision

Scenery glass with a light map is driven like vehicle glass (OPTS-142): the scenery light-map system also drives the glass copy's light input. The glass copy stays, and the light map follows its variable.

## Implementation

- `scenery_runtime/effects/glass_light.rs`: `apply` sets `extension.light` on the part's glass copy, with the scenery copy-on-write rule (`SceneryLightMap::in_place`).
- `scenery_runtime/effects.rs`: a second query for `MeshMaterial3d<GlassMaterial>` parts with a `SceneryLightMap`, disjoint from the standard one by `With`/`Without` filters, and the `Assets<GlassMaterial>` store.
- `scenery_runtime/effects/apply.rs`: a light map that is not on a standard material is passed to `glass_light::apply`.

## Consequences

- Night lighting on station glass and other scenery light maps now shows on the glass pane when AO is on.
- The glass copy is no longer skipped for light-mapped scenery; the OPTS-140 wording is corrected by OPTS-144.
- Not verified in a game run: the pictures before and after (OPTS-143 and OPTS-144 visual checks).
