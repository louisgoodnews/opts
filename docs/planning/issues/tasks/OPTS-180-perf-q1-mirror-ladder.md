---
id: OPTS-180
type: task
title: "Owner decision Q1: approve a mirror-refresh change on the ladder?"
status: done
resolution: completed
priority: critical
severity: null
milestone: M-0187
epic: null
blocked_by: []
relates_to: [OPTS-158]
commits: [8e925e37]
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-180: Owner decision Q1: approve a mirror-refresh change on the ladder?

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0187](../../../src/roadmap/phase-20/M-0187.md) (phase 20) |
| **Status** | done 2027-01-02: owner decided 2026-12-11 to halve the mirror refresh from level 1 or 2; in code from level 1 (`8e925e37`); recorded in `docs/src/roadmap/phase-20/M-0187.md` and [decision 0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md); the measurement stays with OPTS-158, the visual check with OPTS-189 |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 1 |

## Summary

Should the mirror refresh halve from ladder level 1 or 2 (option 1, `lod-culling.md:122-124`), or should the current ladder stay?

## Decision (owner, 2026-12-11)

Mirror refresh is halved from ladder level 1 or 2 (option 1). Implement in M-0187.

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss180-2026-12-24.md](../../../dev/research/iss180-2026-12-24.md). Not carried out: the ladder in `crates/opts-light-quality/src/ladder.rs:44-45` is unchanged. Open: start at level 1 or 2, and whether ambient panes follow the ladder.

## Mirrors on other vehicles (2026-12-26)

Answered from the code ([decision record](../../../dev/decisions/2026-12-26-open-decisions.md), section 4): from level 1 the player's mirrors refresh every 4th frame and the mirrors on other vehicles every 8th (`mirror_every` 4 times `AMBIENT_EVERY_FACTOR` 2, `crates/opts-bevy/src/mirrors/ambient/mod.rs:45`, `:129-132`). The behaviour is kept.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The owner decided this on 2026-12-11 and the change is in code. The open items are about confirming what is in code, not a new choice.

**Evidence (verified).** The ladder starts the cheaper mirror cadence at level 1: `MIRROR_SHED_LEVEL: u8 = 1` at `crates/opts-light-quality/src/ladder.rs:6`, and a picture renders every 4th frame from that level (`ladder.rs:7`, verified). The other-vehicle mirrors run at `mirror_every × AMBIENT_EVERY_FACTOR` (`crates/opts-bevy/src/mirrors/ambient/mod.rs:45` and `:131`, verified), so every 8th frame. That confirms the 2026-12-26 answer in the ticket.

### Question 1. Start the halved refresh at level 1 or at level 2?

- **(A) Level 1, as in code** (recommended). Benefit: the larger CPU saving; already in place. Cost: more stale frames on the reduced ladder steps. Risk: a visible stale mirror.
- **(B) Level 2.** Benefit: mirrors stay live at level 1. Cost: smaller saving. Risk: low.

**Recommendation: (A), recorded as the decision in the ticket.** The ticket's "start at level 1 or 2" is answered by the code. **If the owner defers:** the code stays at level 1.

**Owner provides:** confirmation that level 1 stands.

### Question 2. Do ambient panes follow the ladder?

The answer in the ticket (2026-12-26) is that they do, at every eighth frame, and the behaviour is kept. **Owner provides:** confirmation that the behaviour is kept.

### Question 3. Measurement and visual check

The measurement is open with OPTS-158 (commit `8e925e37`, ticket). **Recommendation:** run the frame-CPU comparison at level 0 and level 1 on the owner's machine, and check a stale mirror at speed. **Owner provides:** the run and the visual check.

**Evidence gaps.** The frame-CPU gain is not measured here.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Halved refresh starts at level 1; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Ambient panes keep refreshing every eighth frame; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Compare levels 0 and 1 and check a mirror at speed; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: done. The question of this ticket is answered and carried out: `MIRROR_SHED_LEVEL = 1` and every 4th frame in `crates/opts-light-quality/src/ladder.rs` (`8e925e37`); the ambient panes follow at every 8th frame (`AMBIENT_EVERY_FACTOR`). Q3 of decision 0096 (compare levels 0 and 1, check a mirror at speed) is no acceptance item of this ticket; the comparison is tracked in OPTS-158 and the visual check in OPTS-189.
