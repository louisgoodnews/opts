---
id: OPTS-317
type: epic
title: "Epic: DDS mip loading sized by projected texture size"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: ["OPTS-318"]
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-317: Epic: DDS mip loading sized by projected texture size
## Description

Reduce texture memory and cold-load bytes for far tiles by reading only the DDS mip levels the projected size needs (report R4; DDS is not streamable in Godot, so OPTS needs its own per-mip reader).

Research report: [runtime-proposals-2026-12-31.md](../../../dev/research/runtime-proposals-2026-12-31.md).

## Planned child tasks (not yet filed)

- Measure: bytes read and RSS per tile, full chain vs cut chain, three reference maps, cold cache.
- Per-mip DDS reader in the OMSI reader layer.
- Chain cache key includes the mip cut.
- Check popping at level changes.
