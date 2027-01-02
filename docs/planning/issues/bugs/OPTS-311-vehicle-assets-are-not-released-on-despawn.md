---
id: OPTS-311
type: bug
title: "Vehicle assets are not released on despawn"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0108
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-311: Vehicle assets are not released on despawn
## Observed behaviour

Found on 2026-10-19 by the M-0108 leak check: every `session.spawn` of the same vehicle adds about 24 images and 29 meshes that `session.despawn` leaves in `Assets`. Over three despawn and spawn cycles on Grundorf the image handles grow (358, 379, 400, 421) and so do the mesh handles (1640, 1669, 1698, 1727), while `entities_live` returns to 5,115 each time. A map change adds 91 images per switch for the same reason.

Located on 2026-12-24, no fix yet: the strong caches keyed by source `AssetId` in `crates/opts-bevy/src/model/cache.rs` (`opaque`, `clamped`, `composed`, `glass_split`) gain a new key per spawn of a per-vehicle image (`texture_and_material.rs:28`) and never evict.

## Expected behaviour

The assets of a despawned vehicle are released, unless another vehicle still uses them.

## Done when

- [ ] The caches release per-vehicle images that no vehicle uses. The card proposes a policy: skip non-path-backed sources, or hold weak handles.
- [ ] A spawn and despawn test per vehicle shows that the asset count returns to its earlier value.

## Decision brief (2026-12-31)

**Number of open questions: 1.**

### Q1. Which release policy for per-vehicle images and meshes?

- **A. Do not cache per-vehicle sources that are not path-backed; load them per spawn.** Benefit: no growth; simple. Cost: slower spawn of the same vehicle. Risk: a spawn-time regression that the benchmark must show is acceptable.
- **B. Hold the four caches through weak handles.** Benefit: Bevy frees an asset when no vehicle holds it. Cost: a cache hit on a freed handle must reload it. Risk: a stale entry that never evicts if the weak handle is not cleared.
- **C. Reference count per vehicle and evict on the last despawn.** Benefit: exact. Cost: bookkeeping in the despawn path. Risk: a missed decrement leaks again.

**Evidence.**
- `crates/opts-bevy/src/model/cache.rs:39-53`: four strong caches keyed by source `AssetId` (`opaque`, `clamped`, `composed`, `glass_split`). A grep of this file finds no `remove`, `retain` or weak-handle use, so nothing evicts. Confirmed.
- The ticket's pointer `crates/opts-bevy/src/model/texture_and_material.rs:28` is stale: the file now sits at `crates/opts-bevy/src/model/o3d_loading/part_builder/texture_and_material.rs`, and line 28 is the texture lookup that creates the per-vehicle key. I checked the line number at the new path.
- The growth figures in the ticket (24 images and 29 meshes per spawn; 91 images per map switch) are not re-measured here (unverified).

**Recommendation: A** for per-vehicle sources (smallest change, no leak), with B as a later refinement if spawn time matters. If the owner defers, each spawn of a vehicle keeps adding assets.

**Owner needs:** a choice of A, B or C; a note on whether slower spawns are acceptable; the leak-check run from M-0108 on the chosen change.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Sources without a path are not cached; they load per spawn; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
