---
id: OPTS-077
type: task
title: "Passengers: the cash desk and open boarding items"
status: blocked
resolution: null
priority: low
severity: minor
milestone: M-0101
epic: null
blocked_by: []
relates_to: []
commits: [8f548da4]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-077: Passengers: the cash desk and open boarding items

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-077 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor |
| **Milestone** | [M-0101](../../../src/roadmap/phase-4/M-0101.md) Doors, Passengers, Tickets and Cash |
| **Status** | blocked: the cash desk has to work in a recorded game run |

## Problem

M-0101's first slice (2026-10-21) and the free-drive rule (OPTS-036, 2026-11-22) are in. The card
states "not complete: cash desk open". Its docs item for the human-count callbacks also lists an E6
experiment note that the status sync did not find.

## Evidence

- `docs/src/roadmap/phase-4/M-0101.md:7`: "not complete: cash desk open".
- `docs/src/roadmap/phase-4/M-0101.md:36`: "the E6 note not found" (status sync 2026-10-25).
- `crates/opts-sim-passengers/src/passengers/fare.rs` exists; no cash-desk flow is recorded in M-0101.

## Next

1. Specify the cash desk (what the player does, what the passengers pay) in `docs/src/simulation/passengers.md`.
2. Build it on the existing fare code, with a test for the paid and unpaid cases.
3. Add the E6 note or remove the claim from the callbacks doc.

## Done when

- The cash desk works in a recorded game run and has a test.
- The E6 item is either written or withdrawn in M-0101.

## Research (2026-12-24)

Desk research: [cash desk and open boarding items](../../../dev/research/iss077-2026-12-24.md). The cash desk model, change rule and paid and unpaid tests are on `master` (`8f548da4`); the driver-facing interaction and `GivenTicket` remain open, and the passengers page still says "not built".

## Decision brief (2026-12-31)

### Q1. What does the player do at the cash desk, and what do passengers pay?

Open: the ticket's Next 1 asks for a spec in `docs/src/simulation/passengers.md` (the page exists, verified). The cash desk model, the change rule and the paid and unpaid tests are on master (`8f548da4`, ticket line 13 and research). The driver-facing interaction is not built.

Options:
- (a) Write the spec for the interaction, then build it on the existing fare code. Benefit: the player's part is designed once. Cost: a design session and a build. Risk: a UI that does not fit the cab.
- (b) Close the cash desk as "model only" for now. Benefit: no new interaction. Cost: the card's "cash desk open" stays unless edited. Risk: the Done-when "works in a recorded game run" is not met.

Recommendation: (a) when M-0101 is the next active work; otherwise (b), with the card saying so. Owner provides: the choice and, for (a), what the player presses.

### Q2. The E6 note: write it or withdraw the claim?

The callback docs claim an E6 experiment note that the status sync did not find (`docs/src/roadmap/phase-4/M-0101.md:36`, verified: the line names "experiment E6"). Options: (a) withdraw the claim from the docs (benefit: cheap, honest; cost: the index-space documentation is missing). (b) Run E6 and write the note (cost: a game run). Recommendation: (a) now, and (b) later if the callbacks need it.

Owner provides: the choice.

### Q3. Driver-facing ticket part (`GivenTicket`).

The test for `GivenTicket` is missing (OPTS-027, M-0101 acceptance 2). This is the same gap in a different ticket. Owner decides whether OPTS-077 or OPTS-027 owns it. Recommendation: OPTS-027 owns the test, and OPTS-077 owns the interaction.

If the owner defers: the cash desk stays model-only, and the E6 claim stays in the docs.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The interaction gets a spec first and is then built on the existing fare code, when M-0101 is the next active work; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Withdraw the E6 claim from the docs; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: OPTS-027 owns the `GivenTicket` test; OPTS-077 owns the interaction; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: blocked, the cash desk has to work in a recorded game run. Done-when 2 is met: the E6 claim is withdrawn in M-0101. The cash desk model and its paid and unpaid tests are on master (`8f548da4`); the interaction waits for a spec when M-0101 is the next active work (decision 0099), and Done-when 1 needs the installation and a game run.
