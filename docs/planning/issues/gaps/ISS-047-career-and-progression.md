---
id: ISS-047
type: gap
title: "Career and progression are promised but not planned"
status: backlog
resolution: null
priority: high
severity: major
milestone: M-0167
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-11-22
updated: 2026-12-27
---

# ISS-047: Career and progression are promised but not planned

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-047. Research item RG-06 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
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
