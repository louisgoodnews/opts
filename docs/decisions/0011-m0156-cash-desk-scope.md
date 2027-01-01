# 0011: M-0156 covers the cash desk with a flat fare; stop-dependent fares stay in M-0170

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the research recommendation (option 2) |
| **Scope** | M-0156, M-0170, OPTS-053, `crates/opts-sim-passengers/src/passengers/fare.rs` |

## Context
The board said "fare computation from the stop is proposed for this scope; owner decision" for M-0156. OPTS-053 records the owner's decision of 2026-11-22 to keep stop-dependent fares separate (M-0170). The card and the board contradicted each other.

## Options
1. Cash desk only: pick a ticket, take money, give change. Still needs a price, so no real use alone.
2. Cash desk plus a flat fare: the price is the chosen ticket's `.otp` value. Matches the M-0156 card. Chosen.
3. Cash desk plus stop-dependent fares now. Pulls M-0170 into M-0156 and ships zone placeholders as rules.

## Decision
Option 2. Stop-dependent fares stay in M-0170. `fare_for_ride` in `fare.rs` stays dormant (no caller) until M-0170. The BOARD line that still says "owner decision" is corrected to say flat fare only.

## Consequences
Change composition (Q-MN04) and bill ranges (Q-MN03) stay unknown, so the change rule is an open item of M-0156.

## Notes
- docs updated 2026-12-01 in commit d8340047 (BOARD M-0156 line, `phase-16/M-0156.md` risks).
