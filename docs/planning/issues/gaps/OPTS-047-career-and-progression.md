---
id: OPTS-047
type: gap
title: "Career and progression are promised but not planned"
status: backlog
resolution: null
priority: low
severity: major
milestone: M-0167
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-047: Career and progression are promised but not planned

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-047. Research item RG-06 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | major (planning) |
| **Milestone** | [M-0167](../../../src/roadmap/phase-18/M-0167.md) Career and Progression (proposed 2026-11-22; owner confirmation of its scope still to come) |
| **Status** | decided 2026-12-27 by the agent (decision 0080): career in scope; the first slice is the money part on the M-0156 cash-desk model, after M-0156; vision unchanged. Open: owner sets costs and fare. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

The vision commits to "single-player career mode with progression" ([vision](../../../src/vision.md), line 89). Nothing plans it.

- A search of `docs/src/` and `docs/audit/` finds "career" in the vision, two meta review pages ([critical review](../../../src/meta/critical-review-2026-10-11.md) and [gap analysis](../../../src/meta/gap-analysis-2026-10-29.md)) and the phase 9 flow page ([flow](../../../src/roadmap/phase-9/flow.md)). No milestone or roadmap line plans it.
- OMSI's career (earning money, buying depots and buses, maintaining vehicles, shift schedules, rankings) is in the paid add-on Bus Company Simulator, not the base game. So this is not an OMSI parity gap.
- LOTUS has challenges that grow over time. Its career claim is unverified.

Severity is major because the vision promises a feature that a player would expect and nothing schedules.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md), section 6 of the report). The store-page description of the paid add-on is used only to say what it is. Its content, economy numbers and rules are not used as a source for OPTS behaviour.

## Work

1. Ask the owner whether career is in scope at all. If it is out, amend the vision line.
2. If it is in, define the first slice in one page: the state (money, owned vehicles, a shift), what ends a session, and what counts as progress.
3. Relate the money part to the cash-desk model in [M-0156](../../../src/roadmap/phase-16/M-0156.md), so there is one money model and not two.
4. Create a proposed milestone with the slice as its scope, and link it from the roadmap.

## Done when

- The owner's decision is recorded in the vision.
- If yes, a proposed milestone exists, with a first-slice scope and a link to M-0156.


## Research (2026-12-23)

[Gameplay scope note, 2026-12-23](../../../dev/research/iss046-050-gameplay-scope-2026-12-23.md)

- Answered: the state a first slice needs and the code that is already on `master` (`crates/opts-game/src/career.rs` and its save section, active in the game with placeholder values, no integration test). Section 3.1.
- Answered: what the session save stores; `career` is not in session-save.md section 4. Section 3.2.
- Answered: the money relation to M-0156. Two money fields exist; the desk ledger is built on base. Proposed single model fed from the desk. Section 3.3.
- Still open for the owner: confirm M-0167 scope, and define costs and fare. Section 3.4 is a proposed first slice.

## Decision brief (2026-12-31)

**Question 1: Is career in the scope of M-0167, and when?** The ticket says the agent decided "career in scope" on 2026-12-27 (decision 0080), with owner confirmation still to come. The vision promises single-player career (`docs/src/vision.md:89`, verified).
- A. Yes, money first, independent of M-0156. Benefit: starts now. Cost: two money models. Risk: high, the ticket's own warning.
- B. Yes, money first, only after M-0156. Benefit: one money model. Cost: waits for M-0156. Risk: low.
- C. No; amend the vision line. Benefit: clear. Cost: a promised feature is dropped. Risk: medium.

*Recommendation: B,* as the decision memo (`docs/dev/research/decision-memos-2026-12-27.md`, item 047) also says. *If deferred:* the agent's decision stands as recorded; the money code keeps placeholder values.

**Question 2: What are the costs and the fare?** The ticket says the owner sets them. Options: (A) set now in the M-0156 cash-desk model; (B) set after a first play test; (C) keep placeholders with a note. *Recommendation:* A, so the numbers live in one model. *If deferred:* the values stay placeholders (`crates/opts-game/src/career.rs`, cited by the ticket; not opened here).

**Question 3: Which money model is the single one?** The ticket finds two money fields, with the desk ledger built on base. Options: (A) the M-0156 desk ledger is the source, and career reads it; (B) career keeps its own. *Recommendation:* A.

**Evidence read:** `OPTS-047` Problem, Research and frontmatter; `docs/src/vision.md:89`. Not opened: the career code and M-0156 (unverified).

**Owner needs:** confirm the scope (Q1), the costs and fare (Q2), and the money model (Q3).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Confirm decision 0080: career in scope, money first, after M-0156; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Costs and fare are set in the M-0156 cash-desk model; the numbers themselves stay open until that model exists; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: The M-0156 desk ledger is the single source; career reads it; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Note, 2027-01-02

2027-01-02 owner: career stays in scope, at the lowest priority. The code in `crates/opts-game/src/career.rs` and its save section is kept; it is not removed. The research recommendation to remove it ([career scope report](../../../dev/research/career-scope-2027-01-02.md)) is not adopted. Status stays backlog until the owner schedules M-0167.

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **Q1.** Decision 2027-01-02 (the owner): In scope, at the lowest priority. Decision 0080 stays: money first, after M-0156. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **C2.** Decision 2027-01-02: Neither. The owner ruled out deletion. The plugin and its save section also stay registered. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **C3.** Decision 2027-01-02: Keep the line and add the priority with its date. The wording "not a career game" in the report is not used. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
- **C4.** Decision 2027-01-02: Not in 1.0. Criterion C13 is left out when the 1.0 list is written. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.
