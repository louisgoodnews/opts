# 0085: OPTS-143: the glass facade check uses one facade near the bus route, with and without AO

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-143](../planning/issues/tasks/OPTS-143-glass-visual-scenery.md); milestone [M-0176](../src/roadmap/phase-12/M-0176.md)

## Context
The glass copies on scenery objects (OPTS-140) have no visual check. The check needs one building facade with glass windows, seen from the street. The desk note of 2026-12-24 covers the glass copy path and the options. The facade itself is chosen in a game run.

## Options
- **A.** One facade near the route, seen by the owner. Low cost.
- **B.** Several facades. Higher cost, more evidence.
- **C.** A test image only. The check would be worth little.

## Decision
Option A. The check uses one facade with glass windows, close to the bus route on the test map, captured with AO on and off. The facade is picked in the game run, and the picture and the numbers are recorded in the ticket.

## Consequences
- Story 3.1 (the view and the AO comparison) is open until the game run is done.
- Story 3.2 (the owner's look) stays open. It is the owner's sign-off, and this decision does not replace it.
- No code is changed here.
