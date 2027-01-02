---
id: OPTS-048
type: gap
title: "Challenges and scoring have no plan"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0172
epic: null
blocked_by: []
relates_to: []
commits: [e34b4f9a, 76ee8c0c]
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-048: Challenges and scoring have no plan

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-048. Research item RG-07 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | [M-0172](../../../src/roadmap/phase-18/M-0172.md) Scenario Editor: Scenarios, Challenges and Scoring (proposed 2026-11-22) |
| **Status** | done: challenges are in the scenario editor (M-0172), with a first rule set (`76ee8c0c`); the scorer has no caller. |

## Problem

LOTUS offers a tight-schedule challenge, a difficult-traffic challenge, special passengers and challenges that grow over time. OPTS has free drive and a sandbox. The vision adds a scenario editor for community challenges ([vision](../../../src/vision.md), line 90), but OPTS has no challenge rules and no scoring. The OMSI base game does not show this as a feature in the inventory.

The editor scope lists timetables, terrain, splines and traffic rules as planned phases ([editor README](../../../src/editor/README.md)). It does not name challenges or scores.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). The challenge rules are OPTS's own. No LOTUS challenge text, rules or layouts are copied, and LOTUS maps and scenarios are not used.

## Work

1. Decide with the owner whether challenges are in scope, and whether they belong to the scenario editor or to play.
2. If yes, define the smallest rule set in one page. A candidate is punctuality against the timetable and passengers carried, both of which OPTS already models.
3. Decide the scoring output: a session summary, or a stored result. A stored result needs the save-format owner.
4. Open a proposed milestone for the first slice, tied to the scenario editor if that is the decision.

## Done when

- The owner's decision is recorded in the vision and in the editor README.
- If yes, the first challenge rule set is written and a proposed milestone exists.


## Research (2026-12-23)

[Gameplay scope note, 2026-12-23](../../../dev/research/iss046-050-gameplay-scope-2026-12-23.md)

- Answered: the three challenge crates exist, were split under OPTS-089, and have no caller. The problem statement is stale. Section 2.1.
- Answered: public punctuality definitions differ; the scorer's symmetric 60 s window is not one of them. Proposed on-time window -60 s to +300 s. Section 2.2.
- Answered: proposed five-rule set with inputs and OPTS sources; stop-time record and missed-stop detector are gaps. Comfort is log-only: no public bus jerk limit found. Section 2.3.
- Still open for the owner: challenge scope in vision and editor README (not recorded), and the scoring output. Section 2.4.

## Decision brief (2026-12-31)

**Question 1: Are challenges in scope, and where do they live?** The vision names a scenario editor for community challenges (`docs/src/vision.md:90`, verified). The editor README does not name challenges (ticket). The challenge crates exist but have no caller (ticket).
- A. In scope, as part of the scenario editor (M-0172). Benefit: matches the vision. Cost: editor work. Risk: low.
- B. In scope for play only. Benefit: a game mode early. Cost: a second home. Risk: medium.
- C. Out of scope; amend the vision line. Benefit: clear. Cost: a promised feature drops. Risk: medium.

*Recommendation: A.* *If deferred:* the three crates stay without a caller; M-0172 stays proposed.

**Question 2: What is the scoring output?** A session summary, or a stored result. A stored result needs the save-format owner (ticket).
- A. Session summary only. Benefit: no save change. Cost: no history. Risk: low.
- B. Stored result. Benefit: history and comparison. Cost: save-format change. Risk: medium.

*Recommendation: A first;* B later with the save-format owner. *If deferred:* no scoring output.

**Question 3: Is the on-time window right?** The ticket proposes -60 s to +300 s, saying public punctuality definitions differ and the scorer's symmetric 60 s window is not one of them (unverified; research not re-read). Options: (A) the proposed window, labelled as an OPTS rule; (B) the scorer's 60 s window; (C) an owner-chosen window. *Recommendation:* A, labelled as OPTS's own rule, not a public standard.

**Evidence read:** `OPTS-048` Problem and Work; `docs/src/vision.md:90`.

**Owner needs:** answers to Q1, Q2 and Q3, and one line in the vision and editor README.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: In scope, as part of the scenario editor (M-0172); see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: The first output is a session summary; nothing is stored; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: On time means -60 s to +300 s, labelled as an OPTS rule, not as a public standard; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **Q1.** Decision 2027-01-02: In scope, in the scenario editor, under M-0172. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.

## Close-out (2027-01-02, swarm b01)

- [x] The decision is recorded in the vision (the scenario editor for community challenges line, which decision [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md) says needs no change) and in the editor README (`76ee8c0c`).
- [x] The first rule set is written on [M-0172](../../../src/roadmap/phase-18/M-0172.md), a proposed milestone (`76ee8c0c`).

Not part of this ticket and still not done: nothing calls the scorer, its window is still the symmetric 60 s, and the pass limits are placeholders.
