# ISS-158: Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0187](../../src/roadmap/phase-20/M-0187.md) (phase 20) |
| **Status** | approved, not started (triage 2026-12-21): the ladder still renders mirrors every 2nd frame on levels 0 to 3 (`ladder.rs:44-45`). Owner decision: cut at level 1 or 2. Game run: five-repetition Spandau measurement. |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §1.1 item 4; §7.4 |

## Summary

Audit figures (not re-measured): about 9 ms of frame time and 17 ms of process CPU per frame for two mirrors on Spandau, 34,474 entities (`docs/src/architecture/lod-culling.md:106-133`). Option 1 (`mirror_every = 4` from ladder level 1 or 2) halves the cost (`lod-culling.md:122-124`).

## Owner decision (2026-12-11)

R4 approved: halve the mirror refresh from ladder level 1 or 2 (option 1, Q1).

## Acceptance

- Option 1 measured with `render.stats` at the same map and pose, five repetitions.
- No change to the default ladder without the owner's approval (Q1).
- Estimate to confirm: two mirrors below 5 ms of frame CPU on Spandau.
