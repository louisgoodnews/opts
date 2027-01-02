---
id: OPTS-046
type: gap
title: "Multiplayer and co-op dispatch have no scope note"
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

# OPTS-046: Multiplayer and co-op dispatch have no scope note

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-046. Research item RG-05 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | none (vision only) |
| **Status** | deferred: owner decision 2026-11-22: vision item, no milestone (board line RG-05); desk research 2026-12-23, see Research below. |

## Problem

The vision lists multiplayer as a long-term item with dispatcher and driver roles ([vision](../../../src/vision.md), line 91). No milestone, roadmap line or design exists for it.

LOTUS offers multiplayer tours, a control centre, a signal box, radio communication and online co-op. Its reviewers criticise the multiplayer performance. According to the research, the OMSI 2 base game has no multiplayer. That statement was not checked against the base manual (report section 2.2).

The gap is a planning gap. The vision names a feature that nothing scopes.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). The design uses OPTS's own state model. LOTUS's multiplayer code and protocol are not used, and no LOTUS content is copied. The LOTUS facts are community or store claims and stay tagged as in the report.

## Work

1. Ask the owner whether multiplayer stays a vision item, is deferred, or is dropped.
2. If it stays, write a short scope note for the vision entry: which roles are in the first version (for example one dispatcher and one driver), and which state is shared (timetable, vehicle position, stop requests).
3. Record the network model question as open. It is not a design decision in this issue.

## Done when

- The vision entry has either a scope note with the decided roles, or a "deferred" or "dropped" mark with the owner's decision date.


## Research (2026-12-23)

[Gameplay scope note, 2026-12-23](../../../dev/research/iss046-050-gameplay-scope-2026-12-23.md)

- Answered: the determinism rules permit lockstep in principle but claim bit equality only on one machine, so cross-machine lockstep is not supported (section 4.1).
- Answered: public Bevy networking crates and their Bevy versions (bevy_replicon, lightyear, bevy_renet, bevy_quinnet target Bevy 0.20; bevy_matchbox 0.15 targets 0.19). Section 4.2.
- Proposed first state for a dispatcher and driver: timetable run state, vehicle pose, boarding counts; stop requests not built (section 4.3).
- Decided already (2026-11-22): vision item, no milestone. Still open for the owner, if it is ever picked up: lockstep or server-authoritative. The vision entry (vision.md:91) has no scope note yet.

## Decision brief (2026-12-31)

**Question 1: Is multiplayer a vision item, deferred, or dropped?** The vision lists it as long-term with dispatcher and driver roles (`docs/src/vision.md:91`, verified). The ticket records "vision item, no milestone" from 2026-11-22.
- A. Keep as a deferred vision item. Benefit: no cost. Cost: the vision entry has no scope note. Risk: low.
- B. Drop it, with the date. Benefit: clear. Cost: loses a stated vision goal. Risk: the owner may regret it.
- C. Write a scope note now. Benefit: done-when 2 met. Cost: design work nobody has asked for yet.

*Recommendation: A.* Write the scope note when someone picks it up. *If deferred:* nothing changes; this is the current state.

**Question 2 (only if picked up): lockstep or server-authoritative?** The research note says lockstep is bit-equal only on one machine, so cross-machine lockstep is not supported (section 4.1, not re-read; unverified).
- A. Server-authoritative. Benefit: works across machines. Cost: a server and latency. Risk: moderate.
- B. Lockstep. Benefit: low bandwidth. Cost: desync risk across machines. Risk: high.

*Recommendation: A,* if ever picked up. *If deferred:* no decision needed now.

**Question 3: Network crate.** Not a decision now. The research lists crates and Bevy versions (unverified).

**Owner needs:** one answer to Question 1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Keep multiplayer as a deferred vision item; write the scope note when someone picks it up; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Server-authoritative, if it is ever picked up; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: No network crate is chosen now; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Note (2027-01-02)

2027-01-02 owner: multiplayer is not an explicit goal; research on player-hosted sessions, see [peer-hosting-2027-01-02.md](../../../dev/research/peer-hosting-2027-01-02.md). Its recommendations are proposals. The status of this ticket is unchanged.

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **Q1.** Decision 2027-01-02 (the owner): Multiplayer is not an explicit goal. A session hosted on a player's own computer may be explored later, at low priority. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **Q2.** Decision 2027-01-02: A listen server, if it is ever built. No lockstep. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **Q3.** Decision 2027-01-02: No crate now. Experiment E1 of the report decides; `bevy_replicon` with the renet adapter is tried first. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **H1.** Decision 2027-01-02: Yes. If peer hosting is built, this is the first version. A second driver comes later. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **H2.** Decision 2027-01-02: Yes, for the first version. The user text says plainly that some connections will fail. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **H3.** Decision 2027-01-02: Not in the first version. It is looked at again after E2, and only as an option that the player switches on. Its terms are then read first; whether they are acceptable stays open. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **H4.** Decision 2027-01-02: Correct all three places. They name replays and reproducible bug reports as the use of determinism, and no longer lockstep multiplayer. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **H5.** Decision 2027-01-02: No ticket now. The ticket is opened when someone picks the topic up. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
