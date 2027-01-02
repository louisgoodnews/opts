---
id: OPTS-053
type: task
title: "Fare computation and stop-dependent prices"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0170
epic: null
blocked_by: []
relates_to: []
commits: [bf4401a4, d64b506a]
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-053: Fare computation and stop-dependent prices

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-053. Research item RG-12 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | [M-0170](../../../src/roadmap/phase-18/M-0170.md) Stop-Dependent Fares (proposed 2026-11-22), kept separate from [M-0156](../../../src/roadmap/phase-16/M-0156.md) Cash Desk and Change, which is not extended |
| **Status** | done: M-0156 excludes stop fares and the open fare questions are on M-0170 (`d64b506a`). |

## Problem

OPTS does not compute fares from the stop. The 2026-11-18 matrix records stop-dependent prices as missing. The vehicle-functions catalogue lists them under "Fare computation and stop-dependent prices" ([vehicle-functions](../../../src/simulation/vehicle-functions.md), lines 250 to 253). The catalogue cites the Urbino fare script for the stop-based fare and the Citaro ticket printer for zone logic. The report did not read the Citaro zone logic in depth.

M-0156 covers the cash desk and change. Its status is open. The change action (`GiveChangeCoin`) is only logged. Its first work item is a money model per trip and per passenger, with fares taken from the ticket pack's prices ([M-0156](../../../src/roadmap/phase-16/M-0156.md)). It does not cover how a fare is computed from the stop.

The report also notes that OMSI's prices rise across 1986 to 1994. That depends on the base manual (section 4.2.3), which the report did not re-read, and on the chronology control (open question 4 in the report).

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). Fare rules are specified from OPTS's own measurements and the public timetable and ticket formats. The fare scripts may be read in prose only, to infer the rule and its inputs. No script text is copied.

## Work

1. Decide whether stop-dependent fares are in M-0156's scope.
2. Read the Citaro zone logic, in prose only, to settle the rule for the zone case.
3. Write the fare rule as a short spec on the M-0156 card: the inputs (stop, trip, ticket pack) and the output (price). State which parts are verified and which come from the script reading.
4. Check the price-rise claim against the base manual and the chronology control before it goes into any spec.

## Done when

- M-0156's scope says whether fare computation is in, with a recorded decision.
- If in, the fare rule spec exists on the card, and the price-rise claim is either checked or marked unverified.

## Research (2026-12-23)

Desk research note: [iss051-100-106 community facts](../../../dev/research/iss051-100-106-community-facts-2026-12-23.md).

- Answered: the 1986 to 1994 span is public (publisher chronology text), but no public source found says fares rise. The repo's "prices rise" claim rests on the base manual, which is not in this worktree; it stays unverified (section 5.1).
- Answered: the repo's ticket and chrono docs show a map or chrono entry can name a ticket pack for a period; prices come from the `.otp` pack (section 5.2).
- Still open: which pack wins when two active chrono entries each name one. Needs a runtime test or OMSI rule source.
- Historical BVG fares found only as fragments (context only, section 5.3). Not for any spec.

## Decision brief (2026-12-31)

### Q1. Is stop-dependent fare computation inside M-0156's scope?

Decision 0035 already answers the stop part: M-0170 builds fares by stops only, and zone fares are not built (`docs/decisions/0035-m0170-bystops-only.md`, Context: ByZones has no data source; the zone table in `crates/opts-sim-passengers/src/passengers/fare.rs` is a placeholder). The ticket still asks for the decision (line 42, and Done-when line 49).

Options:
- (a) Keep M-0156 as it is. Stop fares stay in M-0170, as decision 0035 records. Benefit: no change. Cost: the ticket's "scope decision" is a records edit. Risk: low.
- (b) Extend M-0156 to cover stop fares. Benefit: one milestone for money. Cost: M-0156 grows, and the cash-desk work (OPTS-077) gets bigger. Risk: blurs two milestones the ticket deliberately kept apart (line 25).

Recommendation: (a). Record it on the M-0156 card. If the owner defers, the ticket stays in progress with an open scope line.

Owner provides: a yes to (a).

### Q2. The zone rule (Citaro ticket printer logic).

Open: the rule for the zone case. The ticket asks for a prose-only reading of the script (line 43). No zone data exists in the repository (decision 0035). Options: (a) defer zone fares, and keep the zone case out of the spec (benefit: no unverified rule; cost: zone maps have no fares). (b) Read the script in prose and write a rule marked ❓ (benefit: a spec exists; cost: the rule is unverified). Recommendation: (a) until a map needs zones.

Owner provides: whether any map in scope uses zone fares. Without that, the zone case stays deferred.

### Q3. The 1986 to 1994 price-rise claim.

Unverified: no public source found that fares rise (line 56). The repository's claim rests on the base manual, which is not in this worktree. Options: (a) mark the claim ❓ in the spec; (b) drop it. Recommendation: (a) with the note that the base manual is missing, so it cannot be checked here.

Owner provides: the base manual, or a decision to drop the claim.

### Q4. Which ticket pack wins when two active chrono entries name one each?

Open (line 58). Options: (a) a runtime test with a map that has two overlapping entries (benefit: the answer is observed; cost: a game run under the game lock); (b) the OMSI rule source, if a prose reading is allowed (cost: unverified until read). Recommendation: (a). Until then the code has no known rule for it.

Owner provides: a game run with a map that has two overlapping chrono entries, and the observed pack.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: M-0156 stays as it is; stop fares belong to M-0170; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Zone fares are deferred and the zone case stays out of the spec; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: Mark the price-rise claim ❓ and note that the base manual is missing; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Decision 2027-01-02: A runtime test with two overlapping entries decides; until then the rule is recorded as unknown; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Close-out (2027-01-02, swarm b01)

- [x] M-0156's scope says fare computation from the stop is not in it ([decision 0011](../../../decisions/0011-m0156-cash-desk-scope.md), M-0156 card; confirmed by decision 0099 Q1). Stop fares are M-0170's (`bf4401a4`).
- [x] The price-rise claim is marked unverified on M-0170, with zone fares deferred and the chrono pack precedence recorded as unknown (`d64b506a`).

Not part of this ticket and still not done: the M-0170 game run and the runtime test of two overlapping chrono entries.
