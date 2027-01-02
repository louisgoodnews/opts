---
id: OPTS-050
type: gap
title: "Virtual reality has no decision"
status: backlog
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: [deferred]
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-050: Virtual reality has no decision

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-050. Research item RG-09 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | none (long-term vision item) |
| **Status** | deferred: owner decision 2026-11-22: long-term vision item, no milestone (board line RG-09); desk research 2026-12-23, see Research below. |

## Problem

LOTUS lists virtual reality support. OPTS has no VR code, no milestone and no recorded decision.

- The vision does not mention VR ([vision](../../../src/vision.md)).
- A search of `docs/src/` and `docs/audit/` for VR terms gives no VR plan. The report's own search matched two documents for the pattern "vr", and neither concerns VR.
- The source for the LOTUS claim is the store page. It is a vendor claim and is not checked in play.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). Nothing from LOTUS's VR implementation is used. Any future VR design would come from the vendor's public API documentation.

## Work

1. Ask the owner for a yes or no. The expected answer is out of scope for the current phases.
2. Record the answer in the parity matrix and in the vision's list of non-goals, if the vision has one. If there is no such list, add one line to the vision.
3. If the answer is yes, it depends on the camera and rendering work and needs its own milestone, so do not start it from this issue.

## Done when

- The owner's answer is recorded in the parity matrix row and in the vision.


## Research (2026-12-23)

[Gameplay scope note, 2026-12-23](../../../dev/research/iss046-050-gameplay-scope-2026-12-23.md)

- Answered: the owner's answer is in the vision (vision.md:92). The parity matrix has no VR row, so the second half of Done when is open. Section 5.1.
- Answered: bevy_mod_openxr 0.6.0 targets Bevy 0.19, not OPTS's 0.20; bevy_oxr 0.3.0 targets 0.14. Platforms not verified. Section 5.2.
- Answered: a 90 Hz headset needs 11.1 ms per frame, which the OPTS-185 60 fps high target (16.7 ms) does not meet. Section 5.3.
- Still open: a VR row in the parity matrix (docs), and a VR frame target only if VR is ever picked up (owner).

## Decision brief (2026-12-31)

**Question 1: Record the VR decision in the parity matrix.** The decision is already in the vision: a long-term vision item with no milestone, dated 2026-11-22 (`docs/src/vision.md:92`, verified). The ticket says the parity matrix has no VR row. I did not find the matrix in `docs/src/quality`; its location is unverified.
- A. Add a row: "not planned; long-term vision item". Benefit: closes Done-when. Cost: one line. Risk: none.
- B. Leave without a row. Benefit: none. Cost: Done-when stays open.

*Recommendation: A.* *If deferred:* Done-when stays open; nothing else changes.

**Question 2 (only if VR is ever picked up): frame target.** A 90 Hz headset needs 11.1 ms per frame, while the 60 fps high target is 16.7 ms (ticket, research section 5.3, not re-read). Options: (A) a separate VR target; (B) reuse the 60 fps target. *Recommendation:* none now; decide when VR is picked up.

**Evidence read:** `OPTS-050` Problem, Work and Research; `docs/src/vision.md:92`.

**Owner needs:** one line of wording for the matrix row (Q1). No other decision.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Add a parity row: "not planned; long-term vision item"; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: No VR frame target now; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **Q1.** Decision 2027-01-02: Add one row after TrackIR: "Virtual reality: not planned; long-term vision item (owner, 2026-11-22)". The OMSI column says "not established", since the request comes from LOTUS, not from OMSI. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **Q2.** Decision 2027-01-02: None now. It is set when a VR milestone exists. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
