---
id: OPTS-135
type: task
title: "Visual check of glass with ambient occlusion"
status: blocked
resolution: null
priority: low
severity: minor
milestone: M-0175
epic: null
blocked_by: []
relates_to: []
commits: [fc48e17f]
labels: []
created: 2026-12-04
updated: 2027-01-02
---

# OPTS-135: Visual check of glass with ambient occlusion

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-135 (Epic 4 of [M-0175](../../../src/roadmap/phase-12/M-0175.md)) |
| **Severity** | minor (visual; blocks the AO deliverable of M-0122) |
| **Milestone** | [M-0175](../../../src/roadmap/phase-12/M-0175.md) |
| **Status** | blocked: the cabin-pose comparison (Story 4.1) needs a game run, then the owner's look |

## Goal

The speckle must be gone at the cabin pose, and the interior must still be shaded.

## Story 4.1: the cabin pose comparison

- [ ] Run the game at `bus_interior` with `graphics.aa=smaa` and `graphics.ao=on`, and with `ao=off`, using the scratch harness under `opts-scratch/work/m0122/`. Verified by: the screenshots.
- [ ] Compare the pane crop with `r1-smaa-ao_bus_interior.png`: no speckle. Verified by: image metrics on the same crop as the M-0122 notes.
- [ ] Check the seats stay darker than with `ao=off`. Verified by: the cabin crop metric and a look at the image.

## Story 4.2: bookkeeping

- [ ] Record the result in M-0122 Notes and the board. Verified by: the roadmap and board checks pass.
- [x] Ask the project lead for the before and after look before closing. Done 2026-12-04: the owner accepted the images (artifact https://claude.ai/artifact/E7ABSXQ98K66Yg3n2BfLmn).

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss135-2026-12-24.md)

The cabin-pose numbers are in OPTS-136 and M-0175, but the Story 4.1 boxes are unticked, no after-fix seat value exists, and the owner sign-off conflicts with the 2026-12-13 note in M-0175.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Story 4.1, 4.2 and Research (read). The 2026-12-13 note in M-0175 is cited by the ticket but not opened (unverified).

Open questions: 2.

### Q1. Which sign-off counts: the owner's acceptance of the images on 2026-12-04, or a new look after Story 4.1 is re-run?

- **(a) The 2026-12-04 acceptance counts; close the ticket now.** Benefit: fast. Cost: the Story 4.1 numbers are not recorded, and the ticket's own research says the after-fix seat value does not exist. Risk: a speckle claim without recorded numbers.
- **(b) Re-run Story 4.1 (AO on and off, cabin pose, same crop), record the numbers, then the owner looks once more.** Benefit: the claim is measured. Cost: one game session; one owner look. Risk: low.
- **(c) Close as "no speckle, numbers in OPTS-136", without Story 4.1.** Benefit: fast. Cost: the ticket's own boxes stay unticked.
- **Recommendation: (b).** The numbers decide the claim and the M-0175 note of 2026-12-13 asks for a sign-off that the ticket does not have. **If deferred:** the ticket stays `in-progress`; the glass speckle fix is in use either way.
- **Owner needs to provide:** a game session at `bus_interior` (AO on, AO off) or the screenshots; and the one-time look.

### Q2. Bookkeeping: record the result in M-0122 Notes and the board.

- **Recommendation:** after Q1, one line in M-0122 and BOARD, with the commit hash (BOARD rule). **If deferred:** nothing changes.
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Repeat Story 4.1 and record the numbers; then the owner looks once more; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: After Q1, one line in M-0122 with the commit; the board is generated from the ticket; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

2027-01-02 swarm b07: blocked, Story 4.1 needs a game run at `bus_interior` (AO on and off) and then the owner's look (decision 0099, OPTS-135 Q1); Story 4.2 follows it
