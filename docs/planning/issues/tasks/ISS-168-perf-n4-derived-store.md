---
id: ISS-168
type: task
title: "N4: content-addressed store for every derived product"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0193
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-168: N4: content-addressed store for every derived product

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0193](../../../src/roadmap/phase-20/M-0193.md) (phase 20) |
| **Status** | open: adopted by the owner 2026-12-11; no design or code yet (M-0193 not started); desk research 2026-12-23, see Research below |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N4; §6 C3 |

## Summary

Each derived product (merged instancing mesh, composed ground texture, glass premultiply, foliage flag, parsed native model) is stored under the SHA-256 of its inputs and generator version; shared across maps.


## Owner decision (2026-12-11)

N4 decided 2026-12-11: adopt, prototyped on the instancing meshes first (M-0189, M-0193). Changed 2026-12-11: replaces the earlier "research spike first". C3 (ISS-176) follows once the N4 design is signed off.
## Falsification

- Warm at least 2× faster on two of three maps, or falsified.
- Invalidation when the generator changes is tested.

## Research (2026-12-23)

Full note: [iss163-175 file read and derived store](../../../dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md).

- Answered: key composition (kind, generator version with dependency fingerprint, input hashes, options, platform), invalidation, writers, corruption, eviction (note §4.2 to §4.3). Proposed for sign-off.
- Public prior art with the read mode of each source (Bazel, Unreal DDC, Bevy processor): note §4.4. Most sources were search snippets only.
- Still open: which product is worth the store first (the cold-cost split is not measured; R36 H1 is open), and whether the two other maps show the same split.
