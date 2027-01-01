# 0083: OPTS-052: component swaps stay in their own milestone M-0169, which builds on M-0135 without changing it

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-052](../planning/issues/tasks/OPTS-052-vehicle-component-swaps.md); [M-0169](../src/roadmap/phase-18/M-0169.md); [M-0135](../src/roadmap/phase-14/M-0135.md)

## Context
Displays, on-board computers and ticket printers are not named in M-0135's file. The memo of 2026-12-27 recommended option A (put them into M-0135). But the scope note of 2026-11-25 in M-0135 already records the owner's decision: the component swap is approved as M-0169, which builds on M-0135's override design and does not change its schema. M-0135 stays design-only. M-0169's own status line still said "Proposed ... not approved to start", which contradicts that note.

## Options
- **A.** Add the swaps to M-0135's scope, as the memo suggests. It would change a milestone whose owner decision already went the other way.
- **B.** Keep M-0169 as the owner decided on 2026-11-25; correct its status line.
- **C.** A new proposed item. Not needed: M-0169 already exists.

## Decision
Option B. The component swaps stay in M-0169. M-0135 is not extended. The status line of M-0169 is corrected to "approved 2026-11-25 by the owner (scope note in M-0135); not started".

This departs from the memo's recommendation A because the owner's own decision of 2026-11-25 is more specific than the memo, which was written before that note.

## Consequences
- The OPTS-052 done-when is met by the scope note of M-0135 (2026-11-25) and the corrected status of M-0169.
- The ticket-printer part waits for M-0156 (the ticket model), so a printer swap cannot fork the ticket model. The check against OPTS-053 (stop-dependent fares) is an open step.
- Its tests (a display and a printer module) are part of M-0169's scope when it starts.
