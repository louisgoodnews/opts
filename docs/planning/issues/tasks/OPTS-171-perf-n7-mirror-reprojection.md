---
id: OPTS-171
type: task
title: "N7: mirror image reprojection (render at low rate, reproject in between)"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0187
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-171: N7: mirror image reprojection (render at low rate, reproject in between)

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0187](../../../src/roadmap/phase-20/M-0187.md) (phase 20) |
| **Status** | open: adopted 2026-12-11 with the mirror refresh change; no reprojection code yet (M-0187 not started) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N7 |

## Summary

A mirror image changes slowly; render at a low rate and reproject the last image onto the mirror plane using the player's movement. Estimate: under 0.5 ms per frame replacing 4.5 ms per mirror at rate 2 (`lod-culling.md:122-124`).


## Owner decision (2026-12-11)

N7 decided 2026-12-11: adopt, together with the mirror refresh change (Q1, OPTS-180), checked visually (Q10, OPTS-189).
## Falsification

- Frame CPU at rate 1, rate 2 and reprojection; visual diff against full-rate reference within the shadow-test noise floor.
- Falsified if a stale mirror is visible (`lod-culling.md:129`). Needs owner approval (Q10).

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss171-2026-12-24.md): mirror pictures are plain render targets on a standard material, so reprojection needs a custom material and virtual panels must be excluded. A plane warp is exact only for rotation, so the visual check must include translation.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The owner accepted the idea on 2026-12-11 with a visual check (OPTS-189). What is left is whether reprojection is built at all.

**Premise check (verified).** The slower mirror refresh is already in code: from ladder level 1 the player's mirrors render every 4th frame (`crates/opts-light-quality/src/ladder.rs:6-7` with `MIRROR_SHED_LEVEL = 1`, and `mirror_every` at `:50`). Reprojection code does not exist (`reproject` finds nothing in `crates/`; OPTS-189 note). The ticket still reads as if Q10 were open; OPTS-189 records it as accepted with a visual check.

### Question 1. Build reprojection, keep the slower refresh only, or drop N7?

- **(A) Keep the slower refresh only (recommended for now).** Benefit: already in code; no custom material. Cost: a mirror picture can be up to three frames old (50 ms at 60 fps). Risk: a stale mirror is visible (`lod-culling.md:129`, cited in the ticket).
- **(B) Build reprojection** with a custom material and exclusion of virtual panels. Benefit: the ticket estimates under 0.5 ms per frame against 4.5 ms per mirror at rate 2 (estimate, not measured). Cost: high; a plane warp is exact only for rotation, so translation needs a visual check (OPTS-171 note). Risk: visible warping artifacts.
- **(C) Close N7.** Benefit: no further work. Risk: gives up the estimated gain.

**Recommendation: (A) now. Measure frame CPU at rate 1, rate 2 and with reprojection (the ticket's falsifier) before choosing (B).** **If the owner defers:** the slower refresh stays in place; no harm.

**Owner provides:** a visual check of the slower refresh against a full-rate reference, moving and turning (the noise-floor check in OPTS-189). Build (B) only on a new decision.

### Question 2. Which ticket governs N7 now?

OPTS-171 says "needs owner approval (Q10)"; OPTS-189 records Q10 as accepted with a visual check; M-0187 reads differently again (OPTS-189 note). **Recommendation: the owner records one rule** ("slower refresh now; reprojection only after the measurement"). **Owner provides:** that line.

**Evidence gaps.** The 4.5 ms and 0.5 ms figures are estimates from the audit; I did not measure them.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep the slower refresh; decide on reprojection only after the three-way measurement; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: One rule for OPTS-171, 180 and 189: slower refresh now, reprojection only after the measurement; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
