# ISS-168: N4: content-addressed store for every derived product

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0193](../../src/roadmap/phase-20/M-0193.md) (phase 20) |
| **Status** | adopt (owner, changed 2026-12-11) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §5 N4; §6 C3 |

## Summary

Each derived product (merged instancing mesh, composed ground texture, glass premultiply, foliage flag, parsed native model) is stored under the SHA-256 of its inputs and generator version; shared across maps.


## Owner decision (2026-12-11)

N4 decided 2026-12-11: adopt, prototyped on the instancing meshes first (M-0189, M-0193). Changed 2026-12-11: replaces the earlier "research spike first". C3 (ISS-176) follows once the N4 design is signed off.
## Falsification

- Warm at least 2× faster on two of three maps, or falsified.
- Invalidation when the generator changes is tested.
