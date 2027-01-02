---
id: OPTS-158
type: task
title: "Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau"
status: blocked
resolution: null
priority: critical
severity: null
milestone: M-0187
epic: null
blocked_by: []
relates_to: []
commits: [962e766f, 8e925e37]
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-158: Two mirror cameras cost about 9 ms of a 17 ms frame on Spandau

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0187](../../../src/roadmap/phase-20/M-0187.md) (phase 20) |
| **Status** | blocked: the five-repetition `render.stats` measurement on Spandau needs a game run. |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 4; §7.4 |

## Summary

Audit figures (not re-measured): about 9 ms of frame time and 17 ms of process CPU per frame for two mirrors on Spandau, 34,474 entities (`docs/src/architecture/lod-culling.md:106-133`). Option 1 (`mirror_every = 4` from ladder level 1 or 2) halves the cost (`lod-culling.md:122-124`).

## Owner decision (2026-12-11)

R4 approved: halve the mirror refresh from ladder level 1 or 2 (option 1, Q1).

## Acceptance

- Option 1 measured with `render.stats` at the same map and pose, five repetitions.
- No change to the default ladder without the owner's approval (Q1).
- Estimate to confirm: two mirrors below 5 ms of frame CPU on Spandau.

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss158-2026-12-24.md): the 2026-12-21 refresh change is not in `ladder.rs` yet. The existing data puts rate 4 at about 4 ms of frame time saved for two mirrors, short of the 5 ms estimate, and it also changes the ambient mirrors.

## Mirrors on other vehicles (2026-12-26)

Answered from the code ([decision record](../../../dev/decisions/2026-12-26-open-decisions.md), section 4): from level 1 the player's mirrors refresh every 4th frame and the mirrors on other vehicles every 8th (`mirror_every` 4 times `AMBIENT_EVERY_FACTOR` 2, `crates/opts-bevy/src/mirrors/ambient/mod.rs:45`, `:129-132`). The behaviour is kept.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Priority P0. Evidence: Owner decision, Acceptance, Research and "Mirrors on other vehicles" (read). Code read in this pass: `crates/opts-bevy/src/mirrors/ambient/mod.rs:45` (`AMBIENT_EVERY_FACTOR = 2`) and the `every = mirror_every * AMBIENT_EVERY_FACTOR` line near `:129-132` (read). The 4 ms figure for rate 4 is from the desk note `docs/dev/research/iss158-2026-12-24.md` (named, not opened; unverified).

Open questions: 2.

### Q1. The target of "two mirrors below 5 ms of frame CPU" is not met on the existing data (about 4 ms saved at rate 4, from the desk note). What is the target now?

- **(a) Measure option 1 (`render.stats`, five repetitions, same map and pose) and set the target to the measured value.** Benefit: a real target. Cost: owner machine time. Risk: low.
- **(b) Keep the 5 ms estimate and accept it as a hope.** Benefit: none. Cost: a target that the data already says is not met.
- **Recommendation: (a).** **If deferred:** the change is merged (per the ticket's status), and its value is an estimate.
- **Owner needs to provide:** the Spandau measurement (five runs, same map, same pose).

### Q2. Change the default ladder after measurement?

Acceptance says: no change to the default ladder without the owner's approval (Q1). The owner approved option 1 (R4, 2026-12-11), but the default change itself needs a second approval.

- **(a) The owner decides after the measurement.** Benefit: the decision has numbers. Cost: a later step.
- **(b) Keep the ladder as it is and use option 1 only at level 1 or 2 for the player's own mirror.** Benefit: smaller change. Cost: less saving.
- **Recommendation: (a)**, after Q1. **If deferred:** the change stays in its current form; the mirrors on other vehicles keep their behaviour (answered 2026-12-26).
- **Owner needs to provide:** the approval.

### Decision order for this ticket
Q1, then Q2.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Measure first, then set the target to the measured value; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: The default ladder stays until the measurement; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the five-repetition `render.stats` measurement on Spandau needs a game run. Checked on `origin/master`: the cadence is in code (`8e925e37`, `crates/opts-light-quality/src/ladder.rs`, level 1, every 4th frame). The measurement and the target (decision [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md), Q1) are open. It also covers the level 0 against level 1 comparison of OPTS-180 Q3.
