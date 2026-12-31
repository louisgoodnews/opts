---
id: ISS-311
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
updated: 2026-12-31
---

# ISS-311: Vehicle assets are not released on despawn
## Observed behaviour

Found on 2026-10-19 by the M-0108 leak check: every `session.spawn` of the same vehicle adds about 24 images and 29 meshes that `session.despawn` leaves in `Assets`. Over three despawn and spawn cycles on Grundorf the image handles grow (358, 379, 400, 421) and so do the mesh handles (1640, 1669, 1698, 1727), while `entities_live` returns to 5,115 each time. A map change adds 91 images per switch for the same reason.

Located on 2026-12-24, no fix yet: the strong caches keyed by source `AssetId` in `crates/opts-bevy/src/model/cache.rs` (`opaque`, `clamped`, `composed`, `glass_split`) gain a new key per spawn of a per-vehicle image (`texture_and_material.rs:28`) and never evict.

## Expected behaviour

The assets of a despawned vehicle are released, unless another vehicle still uses them.

## Done when

- [ ] The caches release per-vehicle images that no vehicle uses. The card proposes a policy: skip non-path-backed sources, or hold weak handles.
- [ ] A spawn and despawn test per vehicle shows that the asset count returns to its earlier value.
