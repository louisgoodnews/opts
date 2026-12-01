# 0028: M-0156 uses an OPTS tender and change rule until the OMSI rule is known

| Field | Value |
| :--- | :--- |
| **Status** | decided (agent choice under M-0156; owner or research confirmation pending) |
| **Date** | 2026-12-01 |
| **Decided by** | agent on branch `agent/m0156-cash-desk`, within decision [0011](0011-m0156-cash-desk-scope.md) |
| **Scope** | M-0156: `crates/opts-sim-passengers/src/passengers/cash.rs`, the cash desk of the sales and `givechangecoin` |

## Context
The cash desk needs a rule for what a passenger hands over and how the driver gives change. OMSI's rule is not known: change composition (Q-MN04) and bill ranges (Q-MN03) are open questions. Decision 0011 says the change rule is an open item of M-0156 and must not be invented as OMSI's rule.

## Options
1. Wait for the OMSI rule. The cash desk stays a logged stub.
2. Build the desk with a stated OPTS rule, labelled as OPTS's until the OMSI rule is known. Chosen.
3. Let the driver pick any coin. No rule to test, and the change could not be checked.

## Decision
Option 2. The rule, as implemented in `cash.rs`:
- **Price and tender.** The price is the chosen ticket's `.otp` value (flat fare, decision 0011). A passenger hands over the smallest coin value at least the price; when no coin is that large, the exact price.
- **Short payment.** A tender below the price is refused: nothing is sold, the passenger gets no ticket, and the desk counts a refusal.
- **Change composition.** The change is composed largest coin first: the largest coin no larger than the rest of the change, again and again. A sum no coin can make up is kept by the desk.
- **Giving change.** The driver's `givechangecoin` gives the coin the composition wants next. A coin out of order, or a coin when no change is owed, is refused.
- Money is counted in cents, so the sums are exact.

## Consequences
- The change of a sale is OPTS's, not OMSI's. The card says so until Q-MN04 is answered; a game run may show a different change in OMSI's real rule.
- The tender rule and the composition rule are both OPTS choices. If the owner or the OMSI documentation gives another rule, only `cash.rs` changes, and this record is then superseded.
- Bill ranges are not modelled: the money system lists coins only.
